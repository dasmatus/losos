//! The box's own Tor address, switched on in its settings.

use alloc::string::String;
use alloc::vec::Vec;

/// The line `losos.hidden.tor.enable = true;` of `overrides.nix`.
pub struct TorSetting;

impl TorSetting {
    fn line() -> &'static str {
        "  losos.hidden.tor.enable = true;"
    }

    /// `overrides` with Tor on, or `None` when it says so already. Replaces
    /// an assignment in place, otherwise goes in before the closing brace,
    /// as lososd's `overrides::inject_line` does.
    #[must_use]
    pub fn added_to(overrides: &str) -> Option<String> {
        let line = Self::line();
        let mut lines: Vec<&str> = overrides.lines().collect();
        let assign = |text: &&str| text.contains("losos.hidden.tor.enable") && text.contains('=');
        match lines.iter().position(assign) {
            Some(i) if lines[i].trim() == line.trim() => return None,
            Some(i) => lines[i] = line,
            None => match lines.iter().rposition(|text| text.contains('}')) {
                Some(i) => lines.insert(i, line),
                None => lines.push(line),
            },
        }
        let mut body = lines.join("\n");
        body.push('\n');
        Some(body)
    }
}
