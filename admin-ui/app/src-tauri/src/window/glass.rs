//! Liquid Glass on macOS 26 and later: the system's own glass behind the
//! page, which follows the slider in System Settings by itself, and the
//! slider's place for the glass the page draws.

use tauri::{Manager, WebviewWindow};
use window_vibrancy::{apply_liquid_glass, LiquidGlassOptions};

/// There once the window has the system's glass.
pub(crate) struct Glass;

impl Glass {
    /// Lay the glass under the window's page. An older macOS has none.
    pub(crate) fn lay(window: &WebviewWindow) {
        if apply_liquid_glass(window, LiquidGlassOptions::default()).is_ok() {
            window.manage(Glass);
        }
    }

    pub(crate) fn laid(window: &WebviewWindow) -> bool {
        window.try_state::<Glass>().is_some()
    }

    /// The slider, from clear at 0 to tinted at 1. macOS 26 has only the two
    /// ends, under another name. Apple documents neither, so a macOS that
    /// has neither leaves the page as it is.
    fn amount() -> Option<f64> {
        let read = |name: &str| {
            let answer = std::process::Command::new("/usr/bin/defaults")
                .args(["read", "-g", name])
                .output()
                .ok()?;
            let text = String::from_utf8(answer.stdout).ok()?;
            text.trim().parse::<f64>().ok().filter(|at| at.is_finite())
        };
        ["NSGlassTintAmount", "NSGlassDiffusionSetting"]
            .into_iter()
            .find_map(read)
            .map(|at| at.clamp(0.0, 1.0))
    }

    /// Put the slider's place into the page.
    pub(crate) fn tell(window: &WebviewWindow) {
        let window = window.clone();
        std::thread::spawn(move || {
            let said = serde_json::json!({
                "behind": Glass::laid(&window),
                "amount": Glass::amount(),
            });
            let _ = window.eval(format!("window.__LOSOS_APP__?.glass({said})"));
        });
    }
}
