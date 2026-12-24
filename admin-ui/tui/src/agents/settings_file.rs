//! Writing an AI tool's settings file: a temporary file beside it and a
//! rename, so a tool never reads half a file. Settings can hold keys, so
//! the temporary file is never open to more people than the file it
//! replaces.

use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use super::write_problem;
use crate::problem::Result;

pub(super) struct SettingsFile;

impl SettingsFile {
    /// Put `text` at `path`, with the permissions the file there had.
    pub(super) fn write(path: &Path, text: &str) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|error| write_problem(dir, &error))?;
        }
        let (temp, file) =
            SettingsFile::beside(path).map_err(|error| write_problem(path, &error))?;
        SettingsFile::fill(file, path, text)
            .and_then(|()| std::fs::rename(&temp, path))
            .map_err(|error| {
                let _ = std::fs::remove_file(&temp);
                write_problem(path, &error)
            })
    }

    /// A new empty file in `path`'s folder, under a name nobody can guess.
    /// Only its owner can open it when it is to replace a file.
    fn beside(path: &Path) -> std::io::Result<(PathBuf, File)> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if path.exists() {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        loop {
            let random = hex::encode(rand::random::<[u8; 8]>());
            let temp = path.with_extension(format!("losos-tmp.{random}"));
            match options.open(&temp) {
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                opened => return opened.map(|file| (temp, file)),
            }
        }
    }

    fn fill(mut file: File, path: &Path, text: &str) -> std::io::Result<()> {
        file.write_all(text.as_bytes())?;
        if let Ok(meta) = std::fs::metadata(path) {
            file.set_permissions(meta.permissions())?;
        }
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::SettingsFile;
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    struct Mode;

    impl Mode {
        fn of(path: &Path) -> u32 {
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777
        }
    }

    #[test]
    fn the_file_beside_a_private_one_is_private_before_it_holds_anything() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("agent.json");
        std::fs::write(&path, "{}").unwrap();
        std::fs::set_permissions(&path, Permissions::from_mode(0o600)).unwrap();
        let (temp, _file) = SettingsFile::beside(&path).unwrap();
        assert_eq!(std::fs::read(&temp).unwrap(), b"");
        assert_eq!(Mode::of(&temp), 0o600);
        let (again, _file) = SettingsFile::beside(&path).unwrap();
        assert_ne!(temp, again);
    }

    #[test]
    fn a_replaced_file_keeps_its_permissions_and_leaves_nothing_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        for mode in [0o600, 0o644] {
            let path = dir.path().join("agent.json");
            std::fs::write(&path, "old").unwrap();
            std::fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
            SettingsFile::write(&path, "new").unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
            assert_eq!(Mode::of(&path), mode);
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
