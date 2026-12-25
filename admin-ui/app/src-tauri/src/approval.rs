//! The app approving the sign-in its own `losos` asked for, as the person
//! who has just signed in at `LosOS` Login in the window. They signed in
//! once; the page that asks to compare a code is for a code that comes from
//! somewhere else, and it stays when this does not work out.

use std::time::Duration;

use losos::app::Client;
use tauri::WebviewWindow;

use crate::work::Work;

impl Work {
    /// Approve `code`, and no other, once the window holds a session.
    pub(crate) fn approve_own(&self, code: &str) {
        let (work, code) = (self.clone(), code.to_string());
        // As long as a code lives on the box: ten minutes.
        std::thread::spawn(move || {
            for _ in 0..1200 {
                std::thread::sleep(Duration::from_millis(500));
                if !work.desk().change(work.visit(), |_| {}) || work.approved(&code) {
                    return;
                }
            }
        });
    }

    fn approved(&self, code: &str) -> bool {
        let Some(session) = Session::of(self.window(), self.place().url()) else {
            return false;
        };
        let pin = self.place().pin().as_deref();
        // A box that cannot be reached now is asked again.
        Client::approve(self.place().url(), pin, &session, code).unwrap_or(false)
    }
}

/// The `LosOS` Login session the window holds.
pub(crate) struct Session;

impl Session {
    /// The one for the box at `place`.
    pub(crate) fn of(window: &WebviewWindow, place: &str) -> Option<String> {
        let url = Work::parse(place).ok()?;
        let held = window.cookies_for_url(url).ok()?;
        held.iter()
            .find(|cookie| cookie.name() == "losos_session")
            .map(|cookie| cookie.value().to_string())
    }
}
