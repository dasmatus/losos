//! Changing a folder's access list. Written through a handle, so no link the
//! account lays is followed.

use super::AccessList;
use rustix::fd::AsFd;
use rustix::fs::{fgetxattr, fsetxattr, XattrFlags};
use rustix::io::Errno;

/// The permission bits `perm` for the user `uid`, on a folder.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct AccessGrant {
    uid: u32,
    perm: u16,
}

impl AccessGrant {
    /// Put it on the folder `at`, whose mode is `mode`, keeping every other
    /// entry it has.
    ///
    /// # Errors
    /// A file system without access lists, or one that refuses the change.
    pub fn put_on<Fd: AsFd>(self, at: Fd, mode: u32) -> std::io::Result<()> {
        let name = "system.posix_acl_access";
        let mut raw = vec![0u8; 4096];
        let mut list = match fgetxattr(&at, name, &mut raw[..]) {
            Ok(len) => AccessList::parse(&raw[..len])
                .ok_or_else(|| std::io::Error::other("the folder's access list is not one"))?,
            Err(Errno::NODATA) => AccessList::of_mode(mode),
            Err(e) => return Err(e.into()),
        };
        list.allow(self.uid, self.perm);
        fsetxattr(&at, name, &list.bytes(), XattrFlags::empty())?;
        Ok(())
    }
}
