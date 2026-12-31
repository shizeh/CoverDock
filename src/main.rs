#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
mod discord;
mod geom;
mod lang;
mod route;
mod settings;
#[cfg_attr(not(windows), allow(dead_code))]
mod share;
#[cfg_attr(not(windows), allow(dead_code))]
mod startup;
#[cfg_attr(not(windows), allow(dead_code))]
mod update;
#[cfg_attr(not(windows), allow(dead_code))]
mod uninstall;
#[cfg(windows)]
mod app;
#[cfg(windows)]
mod icons;
#[cfg(windows)]
mod keys;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod win;

fn main() {
    #[cfg(windows)]
    if let Err(e) = app::run() {
        win::alert(&format!(
            "{}\n\n{e}\n\n{}",
            "CoverDock couldn't start:",
            "If this mentions WebView2, install the WebView2 Runtime from Microsoft's site."
        ));
    }
    #[cfg(not(windows))]
    eprintln!("CoverDock only runs on Windows.");
}
