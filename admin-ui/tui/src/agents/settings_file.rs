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
mod tests;
