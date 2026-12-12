//! The Wayland socket: accepts the apps and serves their requests.

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use smithay::backend::renderer::element::surface::WaylandSurfaceRenderElement;
use smithay::backend::renderer::pixman::PixmanRenderer;
use smithay::reexports::wayland_server::{Display, ListeningSocket};

use crate::state::{ClientState, State, WindowInfo};

/// A Wayland server with its listening socket.
pub struct Server {
    display: Display<State>,
    socket: ListeningSocket,
    state: State,
}

impl Server {
    /// Starts listening on the socket at `path`.
    ///
    /// # Errors
    /// Fails if the socket cannot be created, for example when the path is taken.
    pub fn bind(path: &Path) -> io::Result<Self> {
        let display = Display::<State>::new().map_err(|err| io::Error::other(err.to_string()))?;
        let socket = ListeningSocket::bind_absolute(path.to_path_buf())
            .map_err(|err| io::Error::other(err.to_string()))?;
        let state = State::new(&display.handle());
        Ok(Self {
            display,
            socket,
            state,
        })
    }

    /// Accepts new apps and handles the requests that arrived, without waiting.
    ///
    /// # Errors
    /// Fails if the socket or the dispatching breaks.
    pub fn dispatch(&mut self) -> io::Result<()> {
        while let Some(stream) = self.socket.accept()? {
            self.display
                .handle()
                .insert_client(stream, Arc::new(ClientState::default()))?;
        }
        self.display.dispatch_clients(&mut self.state)?;
        self.display.flush_clients()
    }

    /// Calls [`dispatch`](Self::dispatch) until `done` returns true, pausing briefly between
    /// rounds. The main loop of a compositor will wait on the file descriptors instead.
    ///
    /// # Errors
    /// Fails if [`dispatch`](Self::dispatch) fails.
    pub fn run_until(&mut self, mut done: impl FnMut(&Self) -> bool) -> io::Result<()> {
        while !done(self) {
            self.dispatch()?;
            std::thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }

    /// The windows that are open now.
    #[must_use]
    pub fn windows(&self) -> Vec<WindowInfo> {
        self.state.windows()
    }

    /// How many surface commits the apps have made so far: the screen needs a new frame
    /// when this grows.
    #[must_use]
    pub fn commits(&self) -> u64 {
        self.state.commits()
    }

    /// The elements that draw the windows now, front to back.
    pub(crate) fn render_elements(
        &self,
        renderer: &mut PixmanRenderer,
    ) -> Vec<WaylandSurfaceRenderElement<PixmanRenderer>> {
        self.state.render_elements(renderer)
    }
}
