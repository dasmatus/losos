//! The folders inside a Store service's data folder, one for each volume its
//! Compose file names beside `data`.

use super::Tree;
use rustix::fs::{fchmod, fchown, mkdirat, Gid, Mode, Uid, CWD};
use rustix::io::Errno;
use std::path::Path;

/// The data folder of one service, which the service writes to: anything in
/// it may be a link, so nothing here follows one.
pub(super) struct ServiceData<'a> {
    data: &'a Path,
    /// The uid of the account's Docker, which is root in its containers.
    daemon: Option<u32>,
}

impl<'a> ServiceData<'a> {
    pub(super) fn new(data: &'a Path, daemon: Option<u32>) -> Self {
        Self { data, daemon }
    }

    /// Make every one of `dirs` that is not there. The image may write as
    /// any user of its own, so a new one is open; the folders above are not.
    pub(super) fn make(&self, dirs: &[String]) -> std::io::Result<()> {
        let home = Tree::open_dir(CWD, self.data)?;
        let open = Mode::from_raw_mode(0o777);
        for dir in dirs.iter().map(Path::new).filter(|dir| *dir != self.data) {
            let name = dir
                .strip_prefix(self.data)
                .map_err(|_| std::io::Error::other("a volume lies outside the service"))?;
            match mkdirat(&home, name, open) {
                Ok(()) => {
                    let made = Tree::open_dir(&home, name)?;
                    if let Some(daemon) = self.daemon {
                        fchown(
                            &made,
                            Some(Uid::from_raw(daemon)),
                            Some(Gid::from_raw(daemon)),
                        )?;
                    }
                    fchmod(&made, open)?;
                }
                Err(Errno::EXIST) => {
                    Tree::open_dir(&home, name)?;
                }
                Err(error) => return Err(error.into()),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
