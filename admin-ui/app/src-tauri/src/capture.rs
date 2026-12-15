//! Whether the system records or mirrors the screen, for presentation mode
//! in the box's page (`src/lib/presenting.ts`), which hides passwords,
//! keys, codes, addresses and messages while it is on.
//!
//! Only iOS tells an app this (`UIScreen.isCaptured`: a recording, `AirPlay`
//! or a mirrored display). macOS, Windows and Linux have no such signal
//! for a window, so there the person's own switch is the only way in.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{Manager, Runtime, Webview};

/// The last answer, so a page that loads later is told it too.
#[derive(Default)]
pub struct Capture(AtomicBool);

impl Capture {
    /// The event the page's `watchPresenting` listens for.
    fn script(on: bool) -> String {
        format!("window.dispatchEvent(new CustomEvent(\"losos:os-capture\",{{detail:{on}}}))")
    }

    /// Tell one freshly loaded page what the system is doing.
    pub fn tell<R: Runtime>(webview: &Webview<R>) {
        let on = webview.state::<Capture>().0.load(Ordering::SeqCst);
        if on {
            let _ = webview.eval(Self::script(on));
        }
    }

    /// Record a new answer and pass a change on to every window's page.
    #[cfg(target_os = "ios")]
    fn set<R: Runtime>(app: &tauri::AppHandle<R>, on: bool) {
        if app.state::<Capture>().0.swap(on, Ordering::SeqCst) == on {
            return;
        }
        for window in app.webview_windows().values() {
            let _ = window.eval(Self::script(on));
        }
    }

    /// Ask the system once a second, on the main thread UIKit wants.
    #[cfg(target_os = "ios")]
    pub fn watch<R: Runtime>(app: tauri::AppHandle<R>) {
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let (answer, asked) = std::sync::mpsc::channel();
            let ask = app.run_on_main_thread(move || {
                let _ = answer.send(Self::captured());
            });
            match (ask, asked.recv()) {
                (Ok(()), Ok(on)) => Self::set(&app, on),
                _ => return,
            }
        });
    }

    /// Elsewhere there is nothing to ask.
    #[cfg(not(target_os = "ios"))]
    pub fn watch<R: Runtime>(_app: tauri::AppHandle<R>) {}

    /// `UIScreen.isCaptured` is deprecated for the scene's trait
    /// collection, whose reader objc2 marks unsafe; this one is safe and
    /// answers on every iOS the app runs on.
    #[cfg(target_os = "ios")]
    #[expect(deprecated)]
    fn captured() -> bool {
        objc2::MainThreadMarker::new()
            .is_some_and(|mtm| objc2_ui_kit::UIScreen::mainScreen(mtm).isCaptured())
    }
}

#[cfg(test)]
mod tests {
    use super::Capture;

    #[test]
    fn the_page_hears_a_plain_custom_event() {
        assert_eq!(
            Capture::script(true),
            "window.dispatchEvent(new CustomEvent(\"losos:os-capture\",{detail:true}))"
        );
    }
}
