//! The folder on this computer.

use std::fs::{self, Metadata};
use std::io;
use std::path::{Path as File, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sha1::{Digest, Sha1};

use super::names::Name;
use super::tree::{Here, Stamp, Tree};

/// The synced folder.
#[derive(Debug, Clone)]
pub(super) struct Local {
    root: PathBuf,
}

impl Local {
    /// Leave the empty file that says a folder is the synced one. Explorer
    /// shows a name that starts with a dot, so there it is hidden.
    pub(super) fn mark(at: &File) -> io::Result<()> {
        let mut options = fs::OpenOptions::new();
        options.create(true).append(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.attributes(0x2);
        }
        options.open(at).map(drop)
    }

    pub(super) fn new(root: PathBuf) -> Local {
        Local { root }
    }

    pub(super) fn at(&self, path: &str) -> PathBuf {
        let mut full = self.root.clone();
        full.extend(path.split('/'));
        full
    }

    /// Everything in the folder. A link is noted and not followed.
    pub(super) fn scan(&self) -> io::Result<Tree<Here>> {
        let mut found = Tree::new();
        let mut waiting = vec![String::new()];
        while let Some(folder) = waiting.pop() {
            let at = if folder.is_empty() {
                self.root.clone()
            } else {
                self.at(&folder)
            };
            for entry in fs::read_dir(at)? {
                let entry = entry?;
                // A name that is no text cannot be told to the box.
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if Name::ours(&name) {
                    continue;
                }
                let path = if folder.is_empty() {
                    name
                } else {
                    format!("{folder}/{name}")
                };
                // Gone again since the folder was read.
                let Ok(meta) = entry.metadata() else { continue };
                let here = Local::kind(&meta);
                if here == Here::Folder {
                    waiting.push(path.clone());
                }
                found.insert(path, here);
            }
        }
        Ok(found)
    }

    fn kind(meta: &Metadata) -> Here {
        if meta.is_dir() {
            Here::Folder
        } else if meta.is_file() {
            Here::File(Local::stamp_of(meta))
        } else {
            Here::Other
        }
    }

    fn stamp_of(meta: &Metadata) -> Stamp {
        let modified = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .unwrap_or_default();
        Stamp {
            size: meta.len(),
            modified: modified.as_nanos().to_string(),
        }
    }

    /// How the path looks now, or `None` when nothing is there.
    pub(super) fn look(&self, path: &str) -> io::Result<Option<Here>> {
        match fs::symlink_metadata(self.at(path)) {
            Ok(meta) => Ok(Some(Local::kind(&meta))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(super) fn seconds(stamp: &Stamp) -> u64 {
        let nanos: u128 = stamp.modified.parse().unwrap_or_default();
        u64::try_from(nanos / 1_000_000_000).unwrap_or_default()
    }

    pub(super) fn sha1(&self, path: &str) -> io::Result<String> {
        let mut file = fs::File::open(self.at(path))?;
        let mut hash = Sha1::new();
        let mut piece = vec![0; 1 << 16];
        loop {
            let read = io::Read::read(&mut file, &mut piece)?;
            if read == 0 {
                return Ok(hex::encode(hash.finalize()));
            }
            hash.update(&piece[..read]);
        }
    }

    /// Where the file at `path` is written until it is whole.
    pub(super) fn part(&self, path: &str) -> PathBuf {
        let full = self.at(path);
        let part = Name::part(path);
        full.parent().unwrap_or(&self.root).join(part)
    }

    /// Put the whole `part` in place of `path`, dated as on the box, unless
    /// the file changed since `seen`.
    pub(super) fn settle(
        &self,
        part: &File,
        path: &str,
        modified: u64,
        seen: Option<&Here>,
    ) -> io::Result<Option<Stamp>> {
        let time: SystemTime = UNIX_EPOCH + Duration::from_secs(modified);
        fs::File::options()
            .write(true)
            .open(part)?
            .set_modified(time)?;
        let stamp = Local::stamp_of(&fs::metadata(part)?);
        if self.look(path)?.as_ref() != seen {
            fs::remove_file(part)?;
            return Ok(None);
        }
        fs::rename(part, self.at(path))?;
        Ok(Some(stamp))
    }
}
