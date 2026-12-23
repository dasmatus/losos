//! The system's own text size, where it has one, against its usual one.

use super::Scale;

impl Scale {
    /// GTK's text size, which GNOME, KDE and the rest set through its font
    /// resolution. Only on GTK's thread.
    #[cfg(target_os = "linux")]
    pub(super) fn system() -> Option<f64> {
        use gtk::prelude::GtkSettingsExt;
        let dots = gtk::Settings::default()?.gtk_xft_dpi();
        (dots > 0).then(|| f64::from(dots) / 1024.0 / 96.0)
    }

    /// Windows' **Text size**, in percent.
    #[cfg(windows)]
    pub(super) fn system() -> Option<f64> {
        use std::os::windows::process::CommandExt;
        let answer = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Accessibility",
                "/v",
                "TextScaleFactor",
            ])
            // No console window for it.
            .creation_flags(0x0800_0000)
            .output()
            .ok()?;
        Scale::registry(&String::from_utf8_lossy(&answer.stdout))
    }

    /// macOS draws everything at the screen's scale and has no text size for
    /// web views; a phone's page measures its own (`frame.js`).
    #[cfg(not(any(windows, target_os = "linux")))]
    pub(super) fn system() -> Option<f64> {
        None
    }

    /// Read `TextScaleFactor    REG_DWORD    0x96`.
    #[cfg(any(test, windows))]
    fn registry(answer: &str) -> Option<f64> {
        let line = answer
            .lines()
            .find(|line| line.contains("TextScaleFactor"))?;
        let digits = line.split_whitespace().last()?.strip_prefix("0x")?;
        u32::from_str_radix(digits, 16)
            .ok()
            .map(|percent| f64::from(percent) / 100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_text_size_is_read_in_percent() {
        let answer = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Accessibility\r\n    \
                      TextScaleFactor    REG_DWORD    0x96\r\n\r\n";
        assert_eq!(Scale::registry(answer), Some(1.5));
        assert_eq!(
            Scale::registry("ERROR: The system was unable to find"),
            None
        );
    }
}
