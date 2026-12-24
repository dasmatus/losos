//! One named user's entry in a folder's access list (a POSIX ACL).
//!
//! The daemon's user gets search, and nothing more, on the account's folders
//! above an app's data; the account gets to read that data. Written through
//! a handle, so no link the account lays is followed.

use rustix::fd::AsFd;
use rustix::fs::{fgetxattr, fsetxattr, XattrFlags};
use rustix::io::Errno;

/// The tags of an access list's entries, as the kernel stores them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u16)]
enum Tag {
    Owner = 0x01,
    User = 0x02,
    OwningGroup = 0x04,
    Group = 0x08,
    Mask = 0x10,
    Other = 0x20,
}

/// An access list: `(tag, id)` to permission bits, in the kernel's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessList {
    entries: std::collections::BTreeMap<(u16, u32), u16>,
}

impl AccessList {
    /// The list a plain mode stands for.
    #[must_use]
    pub fn of_mode(mode: u32) -> Self {
        let bits = |shift: u32| u16::try_from((mode >> shift) & 7).unwrap_or(0);
        Self {
            entries: [
                ((Tag::Owner as u16, u32::MAX), bits(6)),
                ((Tag::OwningGroup as u16, u32::MAX), bits(3)),
                ((Tag::Other as u16, u32::MAX), bits(0)),
            ]
            .into(),
        }
    }

    /// Give `uid` the permission bits `perm`, and widen the mask to hold them.
    /// What the old mask kept from the others stays kept from them.
    pub fn allow(&mut self, uid: u32, perm: u16) {
        let limited = [Tag::User as u16, Tag::OwningGroup as u16, Tag::Group as u16];
        if let Some(old) = self.entries.get(&(Tag::Mask as u16, u32::MAX)).copied() {
            for ((tag, _), bits) in &mut self.entries {
                if limited.contains(tag) {
                    *bits &= old;
                }
            }
        }
        self.entries.insert((Tag::User as u16, uid), perm);
        let mask = self
            .entries
            .iter()
            .filter(|((tag, _), _)| limited.contains(tag))
            .fold(0, |all, (_, perm)| all | perm);
        self.entries.insert((Tag::Mask as u16, u32::MAX), mask);
    }

    /// Give `uid` `perm` on the folder `at`, whose mode is `mode`, keeping
    /// every other entry it has.
    ///
    /// # Errors
    /// A file system without access lists, or one that refuses the change.
    pub fn grant<Fd: AsFd>(at: Fd, mode: u32, uid: u32, perm: u16) -> std::io::Result<()> {
        let name = "system.posix_acl_access";
        let mut raw = vec![0u8; 4096];
        let mut list = match fgetxattr(&at, name, &mut raw[..]) {
            Ok(len) => Self::parse(&raw[..len])
                .ok_or_else(|| std::io::Error::other("the folder's access list is not one"))?,
            Err(Errno::NODATA) => Self::of_mode(mode),
            Err(e) => return Err(e.into()),
        };
        list.allow(uid, perm);
        fsetxattr(&at, name, &list.bytes(), XattrFlags::empty())?;
        Ok(())
    }

    /// The kernel's form: a version, then `(tag, perm, id)` per entry.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        let mut raw = 2u32.to_le_bytes().to_vec();
        for ((tag, id), perm) in &self.entries {
            raw.extend(tag.to_le_bytes());
            raw.extend(perm.to_le_bytes());
            raw.extend(id.to_le_bytes());
        }
        raw
    }

    /// Read the kernel's form back.
    #[must_use]
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let (version, rest) = raw.split_first_chunk::<4>()?;
        if u32::from_le_bytes(*version) != 2 || rest.len() % 8 != 0 {
            return None;
        }
        let entries = rest
            .as_chunks::<8>()
            .0
            .iter()
            .map(|&[tag, tag_high, bits, bits_high, id @ ..]| {
                let entry = (u16::from_le_bytes([tag, tag_high]), u32::from_le_bytes(id));
                (entry, u16::from_le_bytes([bits, bits_high]))
            })
            .collect();
        Some(Self { entries })
    }
}

#[cfg(test)]
mod tests {
    use super::AccessList;

    #[test]
    fn a_named_user_is_added_and_the_rest_stays() {
        let mut list = AccessList::of_mode(0o700);
        list.allow(990, 1);
        list.allow(991, 5);
        list.allow(990, 1);
        let mut want = 2u32.to_le_bytes().to_vec();
        for (tag, perm, id) in [
            (0x01u16, 7u16, u32::MAX),
            (0x02, 1, 990),
            (0x02, 5, 991),
            (0x04, 0, u32::MAX),
            (0x10, 5, u32::MAX),
            (0x20, 0, u32::MAX),
        ] {
            want.extend(tag.to_le_bytes());
            want.extend(perm.to_le_bytes());
            want.extend(id.to_le_bytes());
        }
        assert_eq!(list.bytes(), want);
        assert_eq!(AccessList::parse(&want), Some(list));
        assert_eq!(AccessList::parse(&[1, 0, 0, 0]), None);
        assert_eq!(AccessList::parse(&[2, 0, 0, 0, 1]), None);
    }

    #[test]
    fn what_the_mask_kept_from_others_stays_kept() {
        // 0700 on a folder with a list sets the mask to nothing.
        let mut raw = 2u32.to_le_bytes().to_vec();
        for (tag, perm, id) in [
            (0x01u16, 7u16, u32::MAX),
            (0x02, 7, 1500),
            (0x04, 5, u32::MAX),
            (0x10, 0, u32::MAX),
            (0x20, 0, u32::MAX),
        ] {
            raw.extend(tag.to_le_bytes());
            raw.extend(perm.to_le_bytes());
            raw.extend(id.to_le_bytes());
        }
        let mut list = AccessList::parse(&raw).unwrap();
        list.allow(990, 1);
        assert_eq!(list.entries[&(0x02, 1500)], 0);
        assert_eq!(list.entries[&(0x04, u32::MAX)], 0);
        assert_eq!(list.entries[&(0x02, 990)], 1);
        assert_eq!(list.entries[&(0x10, u32::MAX)], 1);
    }
}
