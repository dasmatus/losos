//! The background program for this session alone, as the `LosOS` app asks:
//! Quit in its tray stops the syncing too, and the next start of the app or
//! the next sign-in to the computer starts it again.

use std::fs;

use super::Background;
use crate::problem::Result;

impl Background {
    /// Start it, where it was turned on and does not run.
    ///
    /// # Errors
    /// When the session's own service manager refuses.
    pub fn start(&self) -> Result<()> {
        self.managed("start")
    }

    /// Stop it, and leave it turned on for the next session.
    ///
    /// # Errors
    /// When the session's own service manager refuses.
    pub fn stop(&self) -> Result<()> {
        self.managed("stop")
    }

    /// Whether later sessions start it by themselves.
    ///
    /// # Errors
    /// When the session's own service manager refuses.
    pub fn with_sessions(&self, on: bool) -> Result<()> {
        self.managed(if on { "enable" } else { "disable" })
    }

    /// Only systemd starts and stops what is turned on: elsewhere the app
    /// syncs itself, and there is no other program.
    fn managed(&self, verb: &str) -> Result<()> {
        if !cfg!(target_os = "linux") || !self.is_on() {
            return Ok(());
        }
        let unit = format!("{}.service", self.name);
        Background::ask("systemctl", &["--user", verb, &unit])
    }

    /// Forget that it was turned on, without stopping it: an app older than
    /// its tray was started this way, and may be the one asking.
    pub fn forget(&self) {
        if !self.is_on() {
            return;
        }
        if cfg!(windows) {
            let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            let _ = Background::ask("reg", &["delete", key, "/v", &self.name, "/f"]);
            return;
        }
        let _ = self.with_sessions(false);
        let _ = fs::remove_file(self.file());
    }
}
