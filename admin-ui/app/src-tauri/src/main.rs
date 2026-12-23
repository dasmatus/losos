// No console window behind the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let mut words = std::env::args().skip(1);
    match (words.next().as_deref(), words.next()) {
        // Started by the person's session to sync, with no window.
        (Some("--sync"), Some(url)) => losos_app::Alone::run(&url),
        _ => losos_app::run(),
    }
}
