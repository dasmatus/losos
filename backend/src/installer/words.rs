//! What the installer calls itself and says on the console.

use super::{Options, NO_TPM_WARNING};
use losos_install_core::{Committer, Note, UnlockKind, Until};

impl Options {
    /// Who commits the configuration laid on the box.
    #[must_use]
    pub fn committer() -> Committer {
        Committer {
            name: "losos-install".into(),
            email: "losos@local".into(),
            message: "losos install".into(),
        }
    }

    /// What the console says for a note of the plan.
    #[must_use]
    pub fn note_text(&self, note: &Note) -> String {
        match note {
            Note::Drives(ds) => format!("losos-install: target drives: {}", ds.join(" ")),
            Note::Unlock(UnlockKind::Clevis) => format!(
                "losos-install: unlock: TPM2 and a Tang server on this network ({}); recovery key kept inside /persist",
                self.tang.iter().map(|t| t.url.as_str()).collect::<Vec<_>>().join(", ")
            ),
            Note::Unlock(UnlockKind::Tpm) => "losos-install: unlock: TPM2 (disk key sealed to the chip; recovery key kept inside /persist)".to_string(),
            Note::Unlock(UnlockKind::Keyfile) => "losos-install: unlock: keyfile in the initrd (no TPM2 chip, or --no-tpm)".to_string(),
            Note::KeyOnBootPartition => NO_TPM_WARNING.to_string(),
            Note::Stopped(Until::Formatted) => "losos-install: format+mount complete (test mode, no install).".to_string(),
            Note::Stopped(Until::Mounted) => "losos-install: --no-install set; stopping after disko. /mnt is ready.".to_string(),
            Note::Stopped(Until::Installed) | Note::Done => "losos-install: done. Remove the install medium and reboot into the installed system.".to_string(),
        }
    }
}
