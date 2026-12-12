//! `luana-compositor`: the Wayland compositor of the system (D-007, D-013).
//!
//! It opens the first connected display through DRM, draws the background and serves the
//! Wayland socket the apps connect to. It runs as a system service (`luana-compositor.service`).
//!
//! Options: `--drm PATH` (default: the first `/dev/dri/card*`), `--socket PATH`
//! (default `/run/luana/wayland-0`), `--exit-after-first-frame` (used by the image tests:
//! exit with status 0 as soon as one frame has been shown on the display).

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use compositor::{Screen, Server};
use smithay::backend::drm::DrmEvent;
use smithay::reexports::calloop::EventLoop;

/// How long the display may take to show the first frame before we give up.
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(15);

/// How long the loop waits for events before looking at the apps again. The apps' socket
/// will be watched through the event loop, so this wait goes away, once windows are drawn.
const POLL_INTERVAL: Duration = Duration::from_millis(5);

struct Options {
    drm: Option<PathBuf>,
    socket: PathBuf,
    exit_after_first_frame: bool,
}

/// Everything the event loop works on.
struct Loop {
    screen: Screen,
    server: Server,
    frames: u64,
}

fn parse_options() -> Result<Options, String> {
    let mut options = Options {
        drm: None,
        socket: PathBuf::from("/run/luana/wayland-0"),
        exit_after_first_frame: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--drm" => options.drm = Some(args.next().ok_or("--drm needs a path")?.into()),
            "--socket" => options.socket = args.next().ok_or("--socket needs a path")?.into(),
            "--exit-after-first-frame" => options.exit_after_first_frame = true,
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(options)
}

/// The first DRM card of the system.
fn first_card() -> std::io::Result<PathBuf> {
    let mut cards: Vec<PathBuf> = std::fs::read_dir("/dev/dri")?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("card"))
        })
        .collect();
    cards.sort();
    cards
        .into_iter()
        .next()
        .ok_or_else(|| std::io::Error::other("no DRM device in /dev/dri"))
}

fn run(options: &Options) -> Result<(), Box<dyn std::error::Error>> {
    let card = match &options.drm {
        Some(path) => path.clone(),
        None => first_card()?,
    };
    let (screen, notifier) = Screen::open(&card)?;
    let server = Server::bind(&options.socket)?;
    eprintln!(
        "luana-compositor: {} on {}",
        screen.description(),
        card.display()
    );

    let mut event_loop: EventLoop<Loop> = EventLoop::try_new()?;
    event_loop
        .handle()
        .insert_source(notifier, |event, _metadata, state| match event {
            DrmEvent::VBlank(_) => {
                state.frames += 1;
                let shown = state
                    .screen
                    .frame_presented()
                    .and_then(|()| state.screen.render(&state.server));
                if let Err(err) = shown {
                    eprintln!("luana-compositor: {err}");
                }
            }
            DrmEvent::Error(err) => eprintln!("luana-compositor: display error: {err}"),
        })?;

    let mut state = Loop {
        screen,
        server,
        frames: 0,
    };
    state.screen.render(&state.server)?;

    let started = Instant::now();
    loop {
        event_loop.dispatch(POLL_INTERVAL, &mut state)?;
        state.server.dispatch()?;
        if options.exit_after_first_frame {
            if state.frames > 0 {
                println!(
                    "PASS: the display shows frames ({})",
                    state.screen.description()
                );
                return Ok(());
            }
            if started.elapsed() > FIRST_FRAME_TIMEOUT {
                return Err("no frame was shown within the time limit".into());
            }
        }
    }
}

fn main() -> ExitCode {
    let options = match parse_options() {
        Ok(options) => options,
        Err(message) => {
            eprintln!("luana-compositor: {message}");
            return ExitCode::from(2);
        }
    };
    match run(&options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("luana-compositor: {err}");
            ExitCode::FAILURE
        }
    }
}
