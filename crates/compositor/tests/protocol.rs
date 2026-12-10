//! A real Wayland client talks to the compositor over its socket: it opens a window with a
//! shared-memory buffer, and the compositor must list it with its title, id and size.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs::OpenOptions;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use compositor::{Server, WindowInfo};
use wayland_client::protocol::{
    wl_buffer, wl_compositor, wl_registry, wl_shm, wl_shm_pool, wl_surface,
};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

const WIDTH: i32 = 64;
const HEIGHT: i32 = 48;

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
                    client.wm_base = Some(registry.bind(name, version.min(1), queue, ()))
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

fn socket_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("luana-compositor-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("wayland-test")
}

/// Opens a window, shows one buffer in it and stays connected until `finish` is read.
fn run_client(path: PathBuf, title: &'static str, app_id: &'static str) {
    let connection = Connection::from_socket(UnixStream::connect(path).unwrap()).unwrap();
    let mut queue = connection.new_event_queue();
    let handle = queue.handle();
    let mut client = Client::default();
    connection.display().get_registry(&handle, ());
    queue.roundtrip(&mut client).unwrap();

    let compositor = client.compositor.clone().unwrap();
    let shm = client.shm.clone().unwrap();
    let wm_base = client.wm_base.clone().unwrap();

    let surface = compositor.create_surface(&handle, ());
    let xdg_surface = wm_base.get_xdg_surface(&surface, &handle, ());
    let toplevel = xdg_surface.get_toplevel(&handle, ());
    toplevel.set_title(title.to_owned());
    toplevel.set_app_id(app_id.to_owned());
    surface.commit();
    while !client.configured {
        queue.blocking_dispatch(&mut client).unwrap();
    }

    // The pixels are never read in this check, but the pool must be a real file of the
    // right size, as the protocol says
    let stride = WIDTH * 4;
    // Read and write: the compositor maps the pool to read it
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(std::env::temp_dir().join(format!("luana-shm-{}", std::process::id())))
        .unwrap();
    file.set_len(u64::try_from(stride * HEIGHT).unwrap())
        .unwrap();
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
    queue.roundtrip(&mut client).unwrap();
}

#[test]
fn a_window_opened_by_an_app_is_listed_with_its_title_and_size() {
    let path = socket_path("window");
    let mut server = Server::bind(&path).unwrap();
    let client_path = path.clone();
    let client = std::thread::spawn(move || run_client(client_path, "Hello", "org.luana.hello"));

    // Serve until the client is done: it needs the answers to finish. A panic in the client
    // shows up at `join`, instead of leaving this loop waiting for ever.
    server.run_until(|_| client.is_finished()).unwrap();
    client.join().unwrap();

    assert_eq!(
        server.windows(),
        vec![WindowInfo {
            title: Some("Hello".into()),
            app_id: Some("org.luana.hello".into()),
            size: Some((WIDTH, HEIGHT)),
        }]
    );
}

#[test]
fn a_window_is_not_listed_after_its_app_leaves() {
    let path = socket_path("gone");
    let mut server = Server::bind(&path).unwrap();
    let client_path = path.clone();
    let client = std::thread::spawn(move || run_client(client_path, "Short", "org.luana.short"));
    // The client needs the server to answer before it can finish
    server.run_until(|_| client.is_finished()).unwrap();
    client.join().unwrap();
    // The client has gone: its connection is closed, and so is its window
    server
        .run_until(|server| server.windows().is_empty())
        .unwrap();
    assert!(server.windows().is_empty());
}
