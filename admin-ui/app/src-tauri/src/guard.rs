//! What holds the web view to a box's saved certificate. On the desktop
//! every request goes through the pinning gate (`losos-pin-gate`), and the
//! web view is told to take the gate's certificate for the box: an
//! exception in `WebKitGTK`, the key's hash in `WebView2`, the keychain on
//! macOS. The phone web views have no proxy to route, so they refuse.

#[cfg(desktop)]
use std::sync::Arc;

use losos::app::Probe;
#[cfg(desktop)]
use losos_pin_gate::Gate;
use losos_pin_gate::Trust;
use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};

use crate::agent::Agent;
#[cfg(desktop)]
use crate::agent::Controls;
use crate::frame::Frame;
#[cfg(desktop)]
use crate::lan::Lan;
#[cfg(desktop)]
use crate::slides::Slides;
use crate::titlebar::Titlebar;
use crate::window::scale::Scale;
use crate::window::Window;
use crate::{Failure, Start};

/// The gate, once the app has started it.
pub(crate) struct Guard {
    #[cfg(desktop)]
    gate: Gate,
}

impl Guard {
    /// Start the gate every window is made behind.
    /// # Errors
    /// When the gate cannot listen.
    pub(crate) fn start(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(desktop)]
        {
            // macOS keeps the key: the keychain trusts each box's certificate once.
            let store = cfg!(target_os = "macos")
                .then(|| app.path().app_data_dir().map(|dir| dir.join("gate")))
                .transpose()?;
            let gate = tauri::async_runtime::block_on(Gate::start(store, Arc::new(Lan)))?;
            app.manage(Guard { gate });
            app.manage(Slides::default());
        }
        #[cfg(mobile)]
        app.manage(Guard {});
        Ok(())
    }

    /// Make the main window behind the gate. On Windows, never from the
    /// thread that hears its events.
    /// # Errors
    /// When the window cannot be made.
    pub(crate) fn window(app: &AppHandle) -> Result<WebviewWindow, Box<dyn std::error::Error>> {
        let config = app
            .config()
            .app
            .windows
            .iter()
            .find(|window| window.label == "main")
            .map(Window::tiled)
            .ok_or("the window named main is missing")?;
        let bar = Titlebar::ask(app);
        let controls = bar.controls();
        let mut builder = WebviewWindowBuilder::from_config(app, &config)?
            .on_page_load(|window, page| Start::seen(window.app_handle(), page.url()))
            .initialization_script(Frame::script(&bar));
        bar.keep(app);
        if let Some(agent) = Agent::here(controls) {
            builder = builder.user_agent(&agent);
        }
        // The page holds the window's buttons (`frame`), except on macOS.
        #[cfg(desktop)]
        let builder = builder.decorations(controls == Controls::System);
        #[cfg(desktop)]
        {
            let guard = app.state::<Guard>();
            let gate = &guard.gate;
            let own = app.clone();
            let builder = builder
                .proxy_url(gate.proxy_url().parse()?)
                .on_new_window(move |url, asked| Slides::asked(&own, &url, asked));
            // WebView2 takes its proxy from the arguments once they are set, so
            // they carry it, the key the gate signs with and Tauri's own.
            #[cfg(windows)]
            let builder = builder.additional_browser_args(&format!(
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
                 --proxy-server={} --ignore-certificate-errors-spki-list={}",
                gate.proxy_url(),
                gate.key_hash()
            ));
            let window = builder.build()?;
            let own = window.clone();
            app.run_on_main_thread(move || {
                #[cfg(target_os = "macos")]
                crate::window::glass::Glass::lay(&own);
                #[cfg(target_os = "linux")]
                crate::window::pinch::Pinch::take(&own);
                Scale::start(&own);
            })?;
            Ok(window)
        }
        #[cfg(mobile)]
        {
            let window = builder.build()?;
            Scale::start(&window);
            Ok(window)
        }
    }

    /// Hold every connection the window makes to the probed box to the
    /// certificate the probe checked.
    /// # Errors
    /// When the address has no host, or on a phone, when the box's
    /// certificate is its own.
    pub(crate) fn hold(&self, window: &WebviewWindow, probe: &Probe) -> Result<(), Failure> {
        let url: tauri::Url = probe
            .url()
            .parse()
            .map_err(|_| Failure::new("losos::bad_url", "The box's address is not a URL"))?;
        let host = url
            .host_str()
            .ok_or_else(|| Failure::new("losos::bad_url", "The box's address has no host"))?;
        let trust = probe
            .certificate()
            .as_ref()
            .map_or(Trust::Public, |pin| Trust::Pinned(pin.clone()));
        Frame::admit(window.app_handle(), probe.url())?;
        self.hold_host(window, host, trust, probe.url())
    }

    #[cfg(desktop)]
    fn hold_host(
        &self,
        window: &WebviewWindow,
        host: &str,
        trust: Trust,
        _url: &str,
    ) -> Result<(), Failure> {
        let leaf = self
            .gate
            .hold(host, trust)
            .map_err(|error| Failure::new("losos::gate", error.to_string()))?;
        #[cfg(target_os = "linux")]
        crate::window::Window::trust(window, host, &leaf)?;
        #[cfg(target_os = "macos")]
        crate::keychain::Keychain::trust(host, &leaf)?;
        let _ = (window, leaf);
        Ok(())
    }

    #[cfg(mobile)]
    fn hold_host(
        &self,
        window: &WebviewWindow,
        host: &str,
        trust: Trust,
        url: &str,
    ) -> Result<(), Failure> {
        let _ = (window, host);
        match trust {
            Trust::Public => Ok(()),
            Trust::Pinned(_) => Err(Failure::from(losos::problem::Problem::new(
                "losos::certificate_unguarded",
                losos::tr!("native.cert.phone", url = url),
            ))),
        }
    }
}
