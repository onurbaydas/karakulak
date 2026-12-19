//! Karakulak's Wayland compositor. Every window is fullscreen; there is
//! nothing else to show. Started from Smithay's smallvil example (MIT,
//! Copyright (c) 2017 Victor Berger and Victoria Brekenfeld).
//!
//! Usage: karakulak-compositor -- firefox --no-remote

mod brightness;
mod cursor;
mod guest;
mod handlers;
mod input;
mod ipc;
mod keyboard;
mod layout;
mod lock;
mod overlay;
mod pam;
mod pointer;
mod power;
mod screencopy;
mod screens;
mod screenshot;
mod state;
mod udev;
mod winit;

use smithay::reexports::{calloop::EventLoop, wayland_server::Display};
pub use state::State;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        // The installed package's version, or the crate's in a checkout.
        let version = std::process::Command::new("dpkg-query")
            .args(["-W", "-f=${Version}", "karakulak"])
            .output()
            .ok()
            .filter(|o| o.status.success() && !o.stdout.is_empty())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
        println!("karakulak-compositor {version}");
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("--pointer-screen") {
        return Ok(ipc::print_pointer_screen()?);
    }
    init_logging();

    let mut event_loop: EventLoop<State> = EventLoop::try_new()?;
    let display: Display<State> = Display::new()?;
    let mut state = State::new(&mut event_loop, display);

    // Inside another desktop (development) we run as a window; started from a
    // text console we take over the real screens.
    let nested = std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some();
    if nested {
        winit::init_winit(&mut event_loop, &mut state)?;
    } else {
        udev::init_udev(&mut event_loop, &mut state)?;
    }

    let control = ipc::init(&mut event_loop, &state.socket_name.to_string_lossy())?;

    // Child processes connect to us, not to the desktop we run inside, and
    // karakulakd finds our control socket.
    unsafe {
        std::env::set_var("WAYLAND_DISPLAY", &state.socket_name);
        std::env::set_var("KARAKULAK_SOCKET", &control);
    }
    // Services started by D-Bus (the screen sharing portal) find our screens.
    // Not when running as a window: that would point the desktop's own
    // services at us.
    if !nested {
        let _ = std::process::Command::new("dbus-update-activation-environment")
            .args(["--systemd", "WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "KARAKULAK_SOCKET"])
            .spawn();
    }
    if let Some(lock_events) = lock::init(&mut state) {
        event_loop.handle().insert_source(lock_events, |event, _, state| {
            if let smithay::reexports::calloop::channel::Event::Msg(event) = event {
                state.handle_lock_event(event);
            }
        })?;
    }
    power::init(&mut event_loop);
    brightness::init(&mut event_loop, &mut state);
    state::spawn_session();

    event_loop.run(None, &mut state, |state| {
        state.space.refresh();
        state.popups.cleanup();
        let _ = state.display_handle.flush_clients();
    })?;
    Ok(())
}

fn init_logging() {
    if let Ok(env_filter) = tracing_subscriber::EnvFilter::try_from_default_env() {
        tracing_subscriber::fmt().with_env_filter(env_filter).init();
    } else {
        tracing_subscriber::fmt().init();
    }
}
