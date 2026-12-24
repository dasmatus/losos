//! Telling the running smbd what changed: read the configuration again,
//! and drop the connections to a share. Reading it again alone leaves
//! everyone who is connected connected.

use super::Windows;
use std::path::Path;
use std::process::{Command, Stdio};

/// The running smbd, through Samba's `smbcontrol`; none in a test and
/// wherever Samba is not installed, and then there is nobody to tell.
pub(super) struct Smbd<'a> {
    smbcontrol: Option<&'a Path>,
}

impl Windows {
    pub(super) fn smbd(&self) -> Smbd<'_> {
        Smbd {
            smbcontrol: self.smbcontrol.as_deref(),
        }
    }
}

impl Smbd<'_> {
    fn quietly(command: &mut Command) -> std::io::Result<bool> {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
    }

    /// Send `message` to smbd and the helpers that list the shares.
    fn tell(&self, message: &[&str]) -> bool {
        let Some(program) = self.smbcontrol else {
            return true;
        };
        match Self::quietly(Command::new(program).arg("all").args(message)) {
            Ok(true) => true,
            // Not running yet: it reads the files when it starts.
            Ok(false) => {
                tracing::debug!(?message, "smbd did not take the message");
                false
            }
            Err(error) => {
                tracing::warn!(%error, "smbcontrol could not be run");
                false
            }
        }
    }

    /// Have smbd read its configuration again now rather than at its next
    /// look. Samba reads the password file on every sign-in anyway.
    pub(super) fn reload(&self) {
        self.tell(&["reload-config"]);
    }

    /// Close every connection to `share`; false when smbd was not told.
    pub(super) fn close(&self, share: &str) -> bool {
        self.tell(&["close-share", share])
    }

    /// Restart smbd if it runs, which closes every connection to it. Not
    /// waited for: at boot smbd starts after this daemon.
    pub(super) fn restart() -> bool {
        let unit = ["--no-block", "try-restart", "samba-smbd.service"];
        Self::quietly(Command::new("systemctl").args(unit)).unwrap_or(false)
    }
}
