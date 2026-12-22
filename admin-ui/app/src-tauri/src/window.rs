//! The window's own work: the title bar's text, the glass level and, on
//! Linux, the box's certificate in the web view.

use losos::app::Probe;
use tauri::WebviewWindow;

use crate::Failure;

/// What the commands ask of the app's one window.
pub(crate) struct Window;

impl Window {
    /// The native header: the title bar's text on the desktop.
    pub(crate) fn title(window: &WebviewWindow, title: &str) -> Result<(), Failure> {
        window
            .set_title(title)
            .map_err(|e| Failure::new("losos::window", e.to_string()))
    }

    /// The title while `LosOS` Login asks to compare `code`, in two halves
    /// as its page shows it.
    pub(crate) fn with_code(code: &str) -> String {
        match code.split_at_checked(code.len() / 2) {
            Some((first, second)) if !code.contains('-') => format!("LosOS: {first}-{second}"),
            _ => format!("LosOS: {code}"),
        }
    }

    /// The Liquid Glass level's native half. On macOS the window sits on an
    /// `NSVisualEffectView` (sidebar material) while the level is above 0;
    /// the blur radius is Opaline's CSS backdrop blur, since the system
    /// material has no radius to set.
    #[cfg(target_os = "macos")]
    pub(crate) fn glass(window: &WebviewWindow, level: u8) -> Result<(), Failure> {
        use tauri::window::{Effect, EffectState, EffectsBuilder};
        let effects = (level > 0).then(|| {
            EffectsBuilder::new()
                .effect(Effect::Sidebar)
                .state(EffectState::FollowsWindowActiveState)
                .build()
        });
        window
            .set_effects(effects)
            .map_err(|e| Failure::new("losos::window", e.to_string()))
    }

    /// Elsewhere the glass level has no native half: the call answers at once.
    #[cfg(not(target_os = "macos"))]
    pub(crate) fn glass(window: &WebviewWindow, level: u8) {
        let _ = (window, level);
    }

    /// Make `WebKit` trust the box's own certificate for its host.
    #[cfg(target_os = "linux")]
    pub(crate) fn trust(window: &WebviewWindow, probe: &Probe) -> Result<(), Failure> {
        let Some(der) = probe.certificate_der.clone() else {
            return Ok(());
        };
        let url = probe
            .url
            .parse::<tauri::Url>()
            .map_err(|_| Failure::new("losos::bad_url", "The box's address is not a URL"))?;
        let host = url
            .host_str()
            .ok_or_else(|| Failure::new("losos::bad_url", "The box's address has no host"))?
            .to_string();
        let encoded = {
            use base64::Engine as _;
            base64::engine::general_purpose::STANDARD.encode(der)
        };
        let body = encoded
            .as_bytes()
            .chunks(64)
            .map(|chunk| std::str::from_utf8(chunk).unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        let pem = format!("-----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n");
        window
            .with_webview(move |webview| {
                use webkit2gtk::{WebContextExt, WebViewExt};
                let view = webview.inner();
                if let (Some(ctx), Ok(cert)) = (
                    view.context(),
                    webkit2gtk::gio::TlsCertificate::from_pem(&pem),
                ) {
                    ctx.allow_tls_certificate_for_host(&cert, &host);
                }
            })
            .map_err(|e| Failure::new("losos::webview", e.to_string()))
    }

    /// Elsewhere the system decides, by its own trusted certificates.
    #[cfg(not(target_os = "linux"))]
    pub(crate) fn trust(window: &WebviewWindow, probe: &Probe) -> Result<(), Failure> {
        let _ = (window, probe);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_shows_the_code_as_the_page_does() {
        assert_eq!(Window::with_code("TNZMRDPZ"), "LosOS: TNZM-RDPZ");
        assert_eq!(Window::with_code("TNZM-RDPZ"), "LosOS: TNZM-RDPZ");
    }
}
