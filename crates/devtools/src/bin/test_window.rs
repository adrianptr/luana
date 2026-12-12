//! `luana-test-window`: opens one window of a single colour on the compositor and stays
//! open until the compositor goes away (D-007, D-083).
//!
//! It is the app that `tools/test-image.sh` starts to check that a window reaches the
//! display; it is a development tool and never in release images.
//!
//! Usage: `luana-test-window SOCKET_PATH`

use std::io::Write;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::process::ExitCode;

use wayland_client::protocol::{
    wl_buffer, wl_compositor, wl_registry, wl_shm, wl_shm_pool, wl_surface,
};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

const WIDTH: i32 = 320;
const HEIGHT: i32 = 200;
/// Opaque orange, as `Argb8888` bytes in little-endian order (blue, green, red, alpha)
const PIXEL: [u8; 4] = [0x20, 0x90, 0xff, 0xff];

#[derive(Default)]
struct Client {
    compositor: Option<wl_compositor::WlCompositor>,
    shm: Option<wl_shm::WlShm>,
    wm_base: Option<xdg_wm_base::XdgWmBase>,
    configured: bool,
}

impl Dispatch<wl_registry::WlRegistry, ()> for Client {
    fn event(
        client: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        (): &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => client.compositor = Some(registry.bind(name, 1, queue, ())),
                "wl_shm" => client.shm = Some(registry.bind(name, 1, queue, ())),
                "xdg_wm_base" => {
                    client.wm_base = Some(registry.bind(name, version.min(1), queue, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for Client {
    fn event(
        _: &mut Self,
        wm_base: &xdg_wm_base::XdgWmBase,
        event: xdg_wm_base::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            wm_base.pong(serial);
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for Client {
    fn event(
        client: &mut Self,
        surface: &xdg_surface::XdgSurface,
        event: xdg_surface::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            surface.ack_configure(serial);
            client.configured = true;
        }
    }
}

delegate_noop!(Client: ignore wl_compositor::WlCompositor);
delegate_noop!(Client: ignore wl_shm::WlShm);
delegate_noop!(Client: ignore wl_shm_pool::WlShmPool);
delegate_noop!(Client: ignore wl_buffer::WlBuffer);
delegate_noop!(Client: ignore wl_surface::WlSurface);
delegate_noop!(Client: ignore xdg_toplevel::XdgToplevel);

fn run(socket: &str) -> Result<(), Box<dyn std::error::Error>> {
    let connection = Connection::from_socket(UnixStream::connect(socket)?)?;
    let mut queue = connection.new_event_queue();
    let handle = queue.handle();
    let mut client = Client::default();
    connection.display().get_registry(&handle, ());
    queue.roundtrip(&mut client)?;

    let compositor = client.compositor.clone().ok_or("no wl_compositor")?;
    let shm = client.shm.clone().ok_or("no wl_shm")?;
    let wm_base = client.wm_base.clone().ok_or("no xdg_wm_base")?;

    let surface = compositor.create_surface(&handle, ());
    let xdg_surface = wm_base.get_xdg_surface(&surface, &handle, ());
    let toplevel = xdg_surface.get_toplevel(&handle, ());
    toplevel.set_title("Test window".to_owned());
    toplevel.set_app_id("org.luana.test-window".to_owned());
    surface.commit();
    while !client.configured {
        queue.blocking_dispatch(&mut client)?;
    }

    // An anonymous file filled with the colour: the compositor maps it to read the pixels
    let stride = WIDTH * 4;
    let size = usize::try_from(stride * HEIGHT)?;
    let mut file = anonymous_file()?;
    file.write_all(&PIXEL.repeat(size / PIXEL.len()))?;
    let pool = shm.create_pool(file.as_fd(), stride * HEIGHT, &handle, ());
    let buffer = pool.create_buffer(
        0,
        WIDTH,
        HEIGHT,
        stride,
        wl_shm::Format::Argb8888,
        &handle,
        (),
    );
    surface.attach(Some(&buffer), 0, 0);
    surface.commit();

    // Stay open until the compositor closes the connection
    loop {
        queue.blocking_dispatch(&mut client)?;
    }
}

/// A private file in `/tmp`, removed at once so that nothing is left behind.
fn anonymous_file() -> std::io::Result<std::fs::File> {
    let path = std::env::temp_dir().join(format!("luana-test-window-{}", std::process::id()));
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)?;
    std::fs::remove_file(&path)?;
    Ok(file)
}

fn main() -> ExitCode {
    let Some(socket) = std::env::args().nth(1) else {
        eprintln!("usage: luana-test-window SOCKET_PATH");
        return ExitCode::from(2);
    };
    match run(&socket) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            // The compositor leaving is the normal end of the check
            eprintln!("luana-test-window: {err}");
            ExitCode::SUCCESS
        }
    }
}
