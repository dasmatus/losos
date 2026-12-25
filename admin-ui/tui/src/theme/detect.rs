//! What the terminal can show.

use super::Mode;

/// What the terminal can show.
pub struct Detect;

impl Detect {
    pub fn detect_mode(flag: Option<&str>, env: &dyn Fn(&str) -> Option<String>) -> Mode {
        match flag {
            Some("dark") => return Mode::Dark,
            Some("light") => return Mode::Light,
            _ => {}
        }
        if let Some(fgbg) = env("COLORFGBG").filter(|v| !v.is_empty()) {
            if let Some(Ok(bg)) = fgbg.rsplit(';').next().map(str::parse::<u32>) {
                return if bg == 7 || bg >= 9 {
                    Mode::Light
                } else {
                    Mode::Dark
                };
            }
        }
        Mode::Dark
    }

    pub fn detect_truecolor(env: &dyn Fn(&str) -> Option<String>) -> bool {
        let colorterm = env("COLORTERM").unwrap_or_default().to_lowercase();
        if colorterm == "truecolor" || colorterm == "24bit" {
            return true;
        }
        let term = env("TERM").unwrap_or_default();
        term.ends_with("-direct")
            || term.contains("truecolor")
            || term.contains("24bit")
            || env("TERM_PROGRAM").as_deref() == Some("iTerm.app")
            || env("WT_SESSION").is_some()
    }
}
