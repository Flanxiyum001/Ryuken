#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
//! Ryuken: living wallpapers and widgets for the Windows desktop.
mod facts;
mod governor;
mod scenes;
mod state;
#[cfg(windows)]
mod app;
#[cfg(windows)]
mod feeds;
#[cfg(windows)]
mod gfx;
#[cfg(windows)]
mod hub;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod video;
#[cfg(windows)]
mod wall;
#[cfg(windows)]
mod widgets;

#[cfg(windows)]
fn main() {
    std::panic::set_hook(Box::new(|p| {
        eprintln!("[crash] {p}");
        let _ = std::fs::write(state::State::folder().join("crash.log"), p.to_string());
        system::repaint_wallpaper();
    }));
    if let Err(e) = app::run() {
        let text = windows::core::HSTRING::from(format!("Ryuken could not start: {}", e.message()));
        eprintln!("[crash] {e}");
        if std::env::args().any(|a| a == "--render") { std::process::exit(1) }
        unsafe { windows::Win32::UI::WindowsAndMessaging::MessageBoxW(None, &text, windows::core::w!("Ryuken"), windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR); }
        std::process::exit(1);
    }
}
#[cfg(not(windows))]
fn main() { eprintln!("Ryuken runs on Windows.") }
