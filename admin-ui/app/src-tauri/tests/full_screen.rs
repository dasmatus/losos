//! Going full screen, which presenting slides does, in the web engine the
//! Linux app carries. Ubuntu 22.04's `WebKitGTK` 2.50.4 stops the whole
//! program there, so `appimage.yml` runs this on the machine it builds on.
#![cfg(target_os = "linux")]

use std::time::{Duration, Instant};

use gtk::prelude::*;
use webkit2gtk::{gio, SettingsExt, WebView, WebViewExt};

/// Give GTK its turns until `done`, and say whether that came in time.
fn turns(within: Duration, done: impl Fn() -> bool) -> bool {
    let end = Instant::now() + within;
    while !done() {
        if Instant::now() > end {
            return false;
        }
        while gtk::events_pending() {
            gtk::main_iteration();
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

fn run(view: &WebView, script: &str) {
    let nobody = gio::Cancellable::NONE;
    view.evaluate_javascript(script, None, None, nobody, |_| {});
}

#[test]
#[ignore = "needs a display; appimage.yml runs it under Xvfb"]
fn a_page_goes_full_screen_and_back() {
    gtk::init().unwrap();
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    let view = WebView::new();
    let settings = WebViewExt::settings(&view).unwrap();
    settings.set_enable_fullscreen(true);
    window.add(&view);
    window.show_all();

    let titled = |title: &str| view.title().is_some_and(|now| now == title);
    let page = "<title>small</title><script>
        document.onfullscreenchange = () => {
            document.title = document.fullscreenElement ? 'full' : 'left';
        };
    </script>";
    view.load_html(page, None);
    let soon = Duration::from_secs(20);
    assert!(turns(soon, || titled("small")), "the page did not load");

    run(&view, "document.documentElement.requestFullscreen(); 0");
    assert!(turns(soon, || titled("full")), "no full screen");
    // The engine that stops does so just after the page is told.
    turns(Duration::from_secs(2), || false);

    run(&view, "document.exitFullscreen(); 0");
    assert!(turns(soon, || titled("left")), "still full screen");
}
