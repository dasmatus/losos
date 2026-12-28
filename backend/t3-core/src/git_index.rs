//! Git's index, read only for the paths it tracks.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use crate::pack::Unpack;
use crate::{Broken, Root};

/// The folders that would be left out of step although git tracks files in
/// them, such as a `node_modules` that somebody committed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct GitIndex(BTreeSet<String>);

impl GitIndex {
    /// Read the content of an index file, version 2 to 4.
    ///
    /// # Errors
    /// It is not one.
    pub fn read(bytes: &[u8]) -> Result<Self, Broken> {
        let mut body = Unpack::new(bytes);
        let (magic, version) = (body.array::<4>()?, body.number()?);
        if &magic != b"DIRC" || !(2..=4).contains(&version) {
            return Err(Broken::Unreadable);
        }
        let (mut found, mut path) = (Self::default(), Vec::new());
        for _ in 0..body.number()? {
            // Times, owner, size and the object's name come before the flags.
            body.array::<60>()?;
            let flags = body.short()?;
            let extended = flags & 0x4000 != 0;
            if extended {
                body.short()?;
            }
            if version == 4 {
                let dropped = Self::offset(&mut body)?;
                path.truncate(path.len().saturating_sub(dropped));
            } else {
                path.clear();
            }
            let new = Self::name(&mut body)?;
            path.extend_from_slice(&new);
            if version < 4 {
                // Entries are padded with zeros to eight bytes; one is read.
                let length = 62 + if extended { 2 } else { 0 } + new.len() + 1;
                for _ in 0..length.next_multiple_of(8) - length {
                    body.byte()?;
                }
            }
            found.note(&path);
        }
        Ok(found)
    }

    /// The folders, relative to the working tree.
    pub fn folders(self) -> impl Iterator<Item = String> {
        self.0.into_iter()
    }

    fn note(&mut self, path: &[u8]) {
        let mut end = 0;
        for part in path.split(|byte| *byte == b'/') {
            end += part.len();
            if end < path.len() && Root::is_spare(part) {
                if let Ok(folder) = core::str::from_utf8(&path[..end]) {
                    self.0.insert(folder.into());
                }
            }
            end += 1;
        }
    }

    fn name(body: &mut Unpack<'_>) -> Result<Vec<u8>, Broken> {
        let mut name = Vec::new();
        loop {
            match body.byte()? {
                0 => return Ok(name),
                byte => name.push(byte),
            }
        }
    }

    /// Git's variable length number of version 4.
    fn offset(body: &mut Unpack<'_>) -> Result<usize, Broken> {
        let mut byte = body.byte()?;
        let mut value = usize::from(byte & 0x7f);
        while byte & 0x80 != 0 {
            byte = body.byte()?;
            value = value
                .checked_add(1)
                .and_then(|value| value.checked_mul(128))
                .ok_or(Broken::Unreadable)?
                + usize::from(byte & 0x7f);
        }
        Ok(value)
    }
}
