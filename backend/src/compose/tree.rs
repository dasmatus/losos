//! Walking and handing over trees of files.

use rustix::fd::{AsFd, OwnedFd};
use rustix::fs::{chownat, openat, statat, AtFlags, Dir, FileType, Gid, Mode, OFlags, Uid};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{lchown, PermissionsExt};
use std::path::Path;

/// A tree of files on disk.
pub struct Tree;

impl Tree {
    /// Every file under `root`, relative to it.
    ///
    /// # Errors
    /// A folder under `root` that cannot be read.
    pub fn walk(root: &Path) -> std::io::Result<Vec<String>> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let entries = match std::fs::read_dir(&dir) {
                Ok(e) => e,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            for entry in entries {
                let entry = entry?;
                let kind = entry.file_type()?;
                if kind.is_dir() {
                    stack.push(entry.path());
                } else if kind.is_file() {
                    if let Ok(rel) = entry.path().strip_prefix(root) {
                        out.push(rel.to_string_lossy().into_owned());
                    }
                }
            }
        }
        out.sort();
        Ok(out)
    }

    /// Give `path` and everything under it to `uid`, closed to everyone
    /// else, or let everyone read it. Only for a tree in root's own directory.
    pub(super) fn own_tree(path: &Path, uid: Option<u32>) -> std::io::Result<()> {
        let meta = std::fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            return Ok(());
        }
        lchown(path, uid, uid)?;
        // A file keeps its owner's execute bit.
        let mode = if meta.is_dir() || meta.permissions().mode() & 0o100 != 0 {
            0o700
        } else {
            0o600
        };
        let others = if uid.is_none() {
            (mode & 0o500) >> 3 | (mode & 0o500) >> 6
        } else {
            0
        };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode | others))?;
        if meta.is_dir() {
            for entry in std::fs::read_dir(path)? {
                Self::own_tree(&entry?.path(), uid)?;
            }
        }
        Ok(())
    }

    /// Open the folder `name` in `at`, refusing a link.
    ///
    /// # Errors
    /// No such folder, or something else by that name.
    pub fn open_dir<Fd: AsFd>(at: Fd, name: &Path) -> std::io::Result<OwnedFd> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        Ok(openat(at, name, flags, Mode::empty())?)
    }

    /// Give what `from` owns under the open folder `at` to `to`. Links are
    /// handed over, never followed.
    ///
    /// # Errors
    /// An entry that cannot be read or handed over.
    pub fn hand_over<Fd: AsFd>(at: Fd, from: u32, to: u32) -> std::io::Result<()> {
        for entry in Dir::read_from(&at)? {
            let entry = entry?;
            let name = entry.file_name();
            if name == c"." || name == c".." {
                continue;
            }
            let stat = statat(&at, name, AtFlags::SYMLINK_NOFOLLOW)?;
            if FileType::from_raw_mode(stat.st_mode) == FileType::Directory {
                let name = Path::new(std::ffi::OsStr::from_bytes(name.to_bytes()));
                Self::hand_over(Self::open_dir(&at, name)?, from, to)?;
            }
            if stat.st_uid == from {
                let (user, group) = (Uid::from_raw(to), Gid::from_raw(to));
                chownat(
                    &at,
                    name,
                    Some(user),
                    Some(group),
                    AtFlags::SYMLINK_NOFOLLOW,
                )?;
            }
        }
        Ok(())
    }
}
