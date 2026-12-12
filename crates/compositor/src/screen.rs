//! The screen: one DRM output, drawn on the CPU.
//!
//! The renderer is Smithay's pixman one and the buffers are "dumb" DRM buffers, so this
//! works on every display driver with no GPU involved (D-050); the GPU path (GBM + GLES)
//! comes later, for the hardware that has one. It shows a background colour and the windows of the apps on top of it.

use std::fs::OpenOptions;
use std::io;
use std::os::fd::OwnedFd;
use std::path::Path;

use crate::Server;
use smithay::backend::allocator::Fourcc;
use smithay::backend::allocator::dumb::DumbAllocator;
use smithay::backend::drm::compositor::{DrmCompositor, FrameFlags};
use smithay::backend::drm::{DrmDevice, DrmDeviceFd, DrmDeviceNotifier};
use smithay::backend::renderer::ImportDma;
use smithay::backend::renderer::pixman::PixmanRenderer;
use smithay::output::OutputModeSource;
use smithay::reexports::drm::control::{Device as ControlDevice, ModeTypeFlags, connector, crtc};
use smithay::utils::{DeviceFd, Scale, Transform};

/// The colour behind the windows (dark blue, linear RGBA).
const BACKGROUND: [f32; 4] = [0.04, 0.06, 0.12, 1.0];

/// The size of the cursor plane buffers; the cursor itself comes with the input layer.
const CURSOR_SIZE: (u32, u32) = (64, 64);

type Compositor = DrmCompositor<DumbAllocator, DrmDeviceFd, (), DrmDeviceFd>;

/// What [`Screen::render`] did.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    /// How many window elements the frame holds.
    pub windows: usize,
    /// Whether the frame was queued for the display; if so, a vertical blank follows and
    /// no other frame may be queued before [`Screen::frame_presented`].
    pub queued: bool,
}

/// A DRM output being drawn.
pub struct Screen {
    compositor: Compositor,
    renderer: PixmanRenderer,
    // The surface lives inside the compositor, but the device must outlive it
    _device: DrmDevice,
    description: String,
}

/// Wraps a lower-level error with what was being done.
fn failed<E: std::fmt::Display>(what: &'static str) -> impl FnOnce(E) -> io::Error {
    move |err| io::Error::other(format!("{what}: {err}"))
}

impl Screen {
    /// Opens the DRM device at `path`, takes the first connected connector with its preferred
    /// mode and sets it up for drawing. Also returns the source of the device events (page
    /// flips), which the main loop has to watch and answer with
    /// [`frame_presented`](Self::frame_presented).
    ///
    /// # Errors
    /// Fails if the device cannot be opened or has no connected connector, or if the display
    /// cannot be set up.
    pub fn open(path: &Path) -> io::Result<(Self, DrmDeviceNotifier)> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        let fd = DrmDeviceFd::new(DeviceFd::from(OwnedFd::from(file)));
        let (mut device, notifier) =
            DrmDevice::new(fd.clone(), true).map_err(failed("drm device"))?;

        let (connector, mode, crtc) = pick_output(&fd)?;
        let (width, height) = mode.size();
        let name = format!(
            "{}-{}",
            connector.interface().as_str(),
            connector.interface_id()
        );
        let surface = device
            .create_surface(crtc, mode, &[connector.handle()])
            .map_err(failed("drm surface"))?;

        let renderer = PixmanRenderer::new().map_err(failed("pixman renderer"))?;
        let compositor = DrmCompositor::new(
            OutputModeSource::Static {
                size: (i32::from(width), i32::from(height)).into(),
                scale: Scale::from(1.0),
                transform: Transform::Normal,
            },
            surface,
            None,
            DumbAllocator::new(fd.clone()),
            fd,
            [Fourcc::Xrgb8888, Fourcc::Argb8888],
            renderer.dmabuf_formats(),
            CURSOR_SIZE.into(),
            None,
        )
        .map_err(failed("drm compositor"))?;

        let screen = Self {
            compositor,
            renderer,
            _device: device,
            description: format!("{name} {width}x{height}"),
        };
        Ok((screen, notifier))
    }

    /// The connector and the size of the screen, for the logs: `Virtual-1 1280x800`.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Draws a frame and queues it for the next vertical blank. Nothing is queued when
    /// nothing changed since the last frame.
    ///
    /// # Errors
    /// Fails if the frame cannot be drawn or queued.
    pub fn render(&mut self, server: &Server) -> io::Result<Frame> {
        let elements = server.render_elements(&mut self.renderer);
        let drawn = elements.len();
        let frame = self
            .compositor
            .render_frame(
                &mut self.renderer,
                &elements,
                BACKGROUND,
                FrameFlags::DEFAULT,
            )
            .map_err(failed("render frame"))?;
        let queued = !frame.is_empty;
        if queued {
            self.compositor
                .queue_frame(())
                .map_err(failed("queue frame"))?;
        }
        Ok(Frame {
            windows: drawn,
            queued,
        })
    }

    /// Tells the screen that the queued frame is on display (the page flip happened), so the
    /// next one can be queued.
    ///
    /// # Errors
    /// Fails if the display driver reports a problem with the frame.
    pub fn frame_presented(&mut self) -> io::Result<()> {
        self.compositor
            .frame_submitted()
            .map(|_| ())
            .map_err(failed("frame submitted"))
    }
}

/// The first connected connector, its preferred mode and a CRTC that can drive it.
fn pick_output(
    fd: &DrmDeviceFd,
) -> io::Result<(
    connector::Info,
    smithay::reexports::drm::control::Mode,
    crtc::Handle,
)> {
    let resources = fd.resource_handles()?;
    for handle in resources.connectors() {
        let info = fd.get_connector(*handle, false)?;
        if info.state() != connector::State::Connected {
            continue;
        }
        let modes = info.modes();
        let Some(mode) = modes
            .iter()
            .find(|mode| mode.mode_type().contains(ModeTypeFlags::PREFERRED))
            .or_else(|| modes.first())
            .copied()
        else {
            continue;
        };
        for encoder in info.encoders() {
            let encoder = fd.get_encoder(*encoder)?;
            let candidates = resources.filter_crtcs(encoder.possible_crtcs());
            if let Some(crtc) = candidates.first() {
                return Ok((info, mode, *crtc));
            }
        }
    }
    Err(io::Error::other("no connected display found"))
}
