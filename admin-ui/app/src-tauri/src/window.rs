//! The window's own work: the title bar's text, the glass level and, on
//! Linux, the pinning gate's certificate in the web view.

#[cfg(target_os = "macos")]
pub(crate) mod glass;
#[cfg(target_os = "linux")]
pub(crate) mod pinch;
pub(crate) mod scale;

use tauri::utils::config::WindowConfig;
use tauri::WebviewWindow;

use crate::Failure;

/// What the commands ask of the app's one window.
pub(crate) struct Window;

impl Window {
    /// The window as tauri.conf.json has it, on Linux without a least size:
    /// a tiling desktop gives it a tile as small as it likes, and squeezes
    /// the picture of a window that draws itself larger.
    pub(crate) fn tiled(config: &WindowConfig) -> WindowConfig {
        let least = |side: Option<f64>| side.filter(|_| !cfg!(target_os = "linux"));
        WindowConfig {
            min_width: least(config.min_width),
            min_height: least(config.min_height),
            ..config.clone()
        }
    }

    /// The native header: the title bar's text on the desktop.
    pub(crate) fn title(window: &WebviewWindow, title: &str) -> Result<(), Failure> {
        window
            .set_title(title)
            .map_err(|e| Failure::new("losos::window", e.to_string()))
    }

    /// Room for a box's pages: the native page's window is as narrow as a
    /// phone. One the person made wider stays as it is.
    pub(crate) fn grow(window: &WebviewWindow) {
        #[cfg(desktop)]
        {
            let scale = window.scale_factor().unwrap_or(1.0) * scale::Scale::now(window);
            let narrow = window
                .inner_size()
                .is_ok_and(|size| size.to_logical::<f64>(scale).width < 700.0);
            if narrow {
                Window::spread(window, scale);
            }
        }
        #[cfg(mobile)]
        let _ = window;
    }

    /// 1180 × 800, or what the screen has free of it, and all on the screen.
    #[cfg(desktop)]
    fn spread(window: &WebviewWindow, scale: f64) {
        let mut size = tauri::PhysicalSize::new(1180.0 * scale, 800.0 * scale);
        let screen = window.current_monitor().ok().flatten();
        if let (Some(screen), Ok(at)) = (screen, window.outer_position()) {
            let free = screen.work_area();
            let (left, top) = (f64::from(free.position.x), f64::from(free.position.y));
            let (wide, high) = (f64::from(free.size.width), f64::from(free.size.height));
            size = tauri::PhysicalSize::new(size.width.min(wide), size.height.min(high));
            let _ = window.set_position(tauri::PhysicalPosition::new(
                f64::from(at.x).min(left + wide - size.width).max(left),
                f64::from(at.y).min(top + high - size.height).max(top),
            ));
        }
        let _ = window.set_size(size);
    }

    /// The title while `LosOS` Login asks to compare `code`, in two halves
    /// as its page shows it.
    pub(crate) fn with_code(code: &str) -> String {
        match code.split_at_checked(code.len() / 2) {
            Some((first, second)) if !code.contains('-') => format!("LosOS: {first}-{second}"),
            _ => format!("LosOS: {code}"),
        }
    }

    /// The Liquid Glass level's native half before macOS 26 (`glass`): the
    /// window sits on an `NSVisualEffectView` (sidebar material) while the
    /// level is above 0; the blur radius is Opaline's CSS backdrop blur,
    /// since the system material has no radius to set.
    #[cfg(target_os = "macos")]
    pub(crate) fn glass(window: &WebviewWindow, level: u8) -> Result<(), Failure> {
        use tauri::window::{Effect, EffectState, EffectsBuilder};
        if glass::Glass::laid(window) {
            return Ok(());
        }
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

    /// Make `WebKit` take `der` (the pinning gate's certificate) for
    /// `host`; nothing else on the machine trusts it.
    #[cfg(target_os = "linux")]
    pub(crate) fn trust(window: &WebviewWindow, host: &str, der: &[u8]) -> Result<(), Failure> {
        let pem = crate::pem::Pem::certificate(der);
        let host = host.to_string();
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
}

#[cfg(test)]
mod tests;
