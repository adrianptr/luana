//! The protocol state: the globals the compositor offers and the windows of the apps.

use smithay::delegate_compositor;
use smithay::delegate_seat;
use smithay::delegate_shm;
use smithay::delegate_xdg_shell;
use smithay::input::{Seat, SeatHandler, SeatState};
use smithay::reexports::wayland_server::protocol::wl_buffer::WlBuffer;
use smithay::reexports::wayland_server::protocol::wl_seat::WlSeat;
use smithay::reexports::wayland_server::protocol::wl_shm::Format;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DisplayHandle};
use smithay::utils::Serial;
use smithay::wayland::buffer::BufferHandler;
use smithay::wayland::compositor::{
    BufferAssignment, CompositorClientState, CompositorHandler, CompositorState, SurfaceAttributes,
    with_states,
};
use smithay::wayland::shell::xdg::{
    PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
    XdgToplevelSurfaceData,
};
use smithay::wayland::shm::{ShmHandler, ShmState, with_buffer_contents};

/// What the compositor knows about a window of an app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInfo {
    /// The title the app gave to the window.
    pub title: Option<String>,
    /// The application id the app gave to the window.
    pub app_id: Option<String>,
    /// Width and height of the last buffer the app showed; `None` until the window is
    /// mapped (the first buffer has been attached and committed).
    pub size: Option<(i32, i32)>,
}

/// Per-client data: the state `CompositorState` keeps for each client.
#[derive(Default)]
pub(crate) struct ClientState {
    pub(crate) compositor: CompositorClientState,
}

impl smithay::reexports::wayland_server::backend::ClientData for ClientState {}

/// The state of the compositor, owned by the [`Server`](crate::Server).
pub(crate) struct State {
    compositor: CompositorState,
    shm: ShmState,
    xdg_shell: XdgShellState,
    seat_state: SeatState<Self>,
    windows: Vec<Window>,
}

/// A toplevel surface and the size of the last buffer shown in it.
struct Window {
    toplevel: ToplevelSurface,
    size: Option<(i32, i32)>,
}

impl State {
    pub(crate) fn new(display: &DisplayHandle) -> Self {
        Self {
            compositor: CompositorState::new::<Self>(display),
            // The two formats every client must be able to use (the Wayland protocol)
            shm: ShmState::new::<Self>(display, [Format::Argb8888, Format::Xrgb8888]),
            xdg_shell: XdgShellState::new::<Self>(display),
            seat_state: SeatState::new(),
            windows: Vec::new(),
        }
    }

    /// The windows that are still open.
    pub(crate) fn windows(&self) -> Vec<WindowInfo> {
        self.windows
            .iter()
            .filter(|window| window.toplevel.alive())
            .map(|window| {
                let role = with_states(window.toplevel.wl_surface(), |states| {
                    states
                        .data_map
                        .get::<XdgToplevelSurfaceData>()
                        .and_then(|data| data.lock().ok())
                        .map(|role| (role.title.clone(), role.app_id.clone()))
                });
                let (title, app_id) = role.unwrap_or_default();
                WindowInfo {
                    title,
                    app_id,
                    size: window.size,
                }
            })
            .collect()
    }
}

impl CompositorHandler for State {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }

    // The only place that adds clients is `Server::dispatch`, which always attaches a
    // `ClientState`; Smithay offers no way to answer "no state" here.
    #[allow(clippy::expect_used)]
    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client
            .get_data::<ClientState>()
            .expect("every client is inserted with a ClientState")
            .compositor
    }

    fn commit(&mut self, surface: &WlSurface) {
        // The buffer is only measured: its pixels reach the screen through the renderer of
        // the next layer. Releasing it tells the app it may draw again.
        let assignment = with_states(surface, |states| {
            states
                .cached_state
                .get::<SurfaceAttributes>()
                .current()
                .buffer
                .take()
        });
        if let Some(BufferAssignment::NewBuffer(buffer)) = assignment {
            let size = with_buffer_contents(&buffer, |_, _, data| (data.width, data.height));
            if let Some(window) = self
                .windows
                .iter_mut()
                .find(|window| window.toplevel.wl_surface() == surface)
            {
                window.size = size.ok();
            }
            buffer.release();
        }
    }
}

impl BufferHandler for State {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}

impl ShmHandler for State {
    fn shm_state(&self) -> &ShmState {
        &self.shm
    }
}

impl XdgShellHandler for State {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        surface.send_configure();
        self.windows.push(Window {
            toplevel: surface,
            size: None,
        });
    }

    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {}

    fn grab(&mut self, _surface: PopupSurface, _seat: WlSeat, _serial: Serial) {}

    fn reposition_request(
        &mut self,
        _surface: PopupSurface,
        _positioner: PositionerState,
        _token: u32,
    ) {
    }
}

impl SeatHandler for State {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn focus_changed(&mut self, _seat: &Seat<Self>, _focused: Option<&WlSurface>) {}

    fn cursor_image(
        &mut self,
        _seat: &Seat<Self>,
        _image: smithay::input::pointer::CursorImageStatus,
    ) {
    }
}

delegate_compositor!(State);
delegate_seat!(State);
delegate_shm!(State);
delegate_xdg_shell!(State);
