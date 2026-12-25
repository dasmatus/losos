//! Writing the files Samba and systemd read, each in one step.

use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use losos_windows_core::{Kept, Ready, Records};

use super::Windows;

/// Who may read a file.
#[derive(Clone, Copy)]
pub(super) enum File {
    /// Root alone: it holds NT hashes.
    Private,
    Public,
}

impl File {
    fn mode(self) -> u32 {
        match self {
            Self::Private => 0o600,
            Self::Public => 0o644,
        }
    }

    /// Replace `path` with `bytes` unless it already holds them.
    pub(super) fn replace(self, path: &Path, bytes: &[u8]) -> anyhow::Result<bool> {
        if std::fs::read(path).is_ok_and(|kept| kept == bytes) {
            return Ok(false);
        }
        self.write(path, bytes)?;
        Ok(true)
    }

    pub(super) fn write(self, path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
        let name = path
            .file_name()
            .map_or_default(|name| name.to_string_lossy().into_owned());
        let staged = path.with_file_name(format!(".{name}.tmp"));
        {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(self.mode())
                .open(&staged)?;
            file.write_all(bytes)?;
            file.sync_all()?;
        }
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(self.mode()))?;
        std::fs::rename(&staged, path)?;
        Ok(())
    }
}

impl Windows {
    /// Write the account records of those who are `ready` and remove
    /// everyone else's.
    pub(super) fn write_userdb(&self, ready: &[Ready<'_>]) -> anyhow::Result<bool> {
        std::fs::create_dir_all(&self.userdb)?;
        let mut changed = false;
        let mut kept = Kept::default();
        for person in ready {
            let records = Records::of(person)?;
            for (name, bytes) in records.files() {
                changed |= File::Public.replace(&self.userdb.join(name), bytes)?;
            }
            for (name, target) in records.links() {
                let path = self.userdb.join(name);
                if std::fs::read_link(&path).ok().as_deref() != Some(Path::new(target)) {
                    let _ = std::fs::remove_file(&path);
                    std::os::unix::fs::symlink(target, &path)?;
                    changed = true;
                }
            }
            kept.add(records);
        }
        for entry in std::fs::read_dir(&self.userdb)?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let target = std::fs::read_link(entry.path()).ok();
            let target = target.as_ref().map(|target| target.to_string_lossy());
            if kept.is_stale(&name, target.as_deref()) {
                std::fs::remove_file(entry.path())?;
                changed = true;
            }
        }
        Ok(changed)
    }
}
