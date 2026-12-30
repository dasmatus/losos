//! What a press in the tray's menu does, and the same one on the page.

use std::sync::atomic::Ordering;

use tauri::{AppHandle, Manager};

use super::{Choice, Resident};
use crate::sync::Sync;

impl Resident {
    /// Do what was chosen in the tray or on the page.
    pub(crate) fn chosen(app: &AppHandle, choice: Choice) {
        let app = app.clone();
        std::thread::spawn(move || {
            let resident = app.state::<Resident>();
            match choice {
                Choice::Open => return Resident::open(&app),
                Choice::Folder(url) => return Sync::reveal(&app, &url),
                Choice::Pause => Sync::pause_all(&app, true),
                Choice::Resume => Sync::pause_all(&app, false),
                Choice::Stay => {
                    let on = !resident.stays();
                    resident.stays.turn(on);
                    Sync::with_sessions(&app, on);
                }
                Choice::Quit => {
                    resident.quitting.store(true, Ordering::Relaxed);
                    return app.exit(0);
                }
            }
            Resident::refresh(&app);
            if let Some(window) = app.get_webview_window("main") {
                Sync::tell(&window);
            }
        });
    }
}
