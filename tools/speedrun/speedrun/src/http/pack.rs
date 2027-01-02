//! SRP1 packs: per object its id, a u32 length and its stored bytes.

use std::io::{Read, Write};

use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;

use crate::error::{Area, Result};
use crate::repo::FsStore;

/// The first bytes of every pack, naming its format.
#[derive(Clone, Copy)]
enum Magic {
    Srp1,
}

impl Magic {
    fn bytes(self) -> &'static [u8; 4] {
        match self {
            Magic::Srp1 => b"SRP1",
        }
    }
}

/// Objects and bytes a pack carried.
#[derive(Clone, Copy, Default, losos_fields::Fields)]
#[fields(get)]
pub(super) struct Carried {
    objects: usize,
    bytes: u64,
}

/// Where one object's stored bytes lie in a pack.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(copy)]
pub(crate) struct Packed {
    offset: u64,
    len: usize,
}

pub(crate) struct Pack;

impl Pack {
    /// Write the objects of `plan`, in order; returns the bytes sent.
    pub(crate) fn write<W: Write>(store: &FsStore, plan: &[ObjectId], out: &mut W) -> Result<u64> {
        out.write_all(Magic::Srp1.bytes())?;
        let mut bytes = 0u64;
        for id in plan {
            let missing = || Area::Http.fail(format!("object {} is missing", id.short()));
            let raw = store.raw_bytes(id)?.ok_or_else(missing)?;
            let len = u32::try_from(raw.len())
                .map_err(|_| Area::Http.fail(format!("object {} is too big", id.short())))?;
            out.write_all(&id.bytes())?;
            out.write_all(&len.to_be_bytes())?;
            out.write_all(&raw)?;
            bytes += u64::from(len);
        }
        out.write_all(&[0u8; 32])?;
        Ok(bytes)
    }

    /// Read a pack into `store`, checking every object's hash.
    pub(super) fn read<R: Read>(store: &mut FsStore, input: &mut R) -> Result<Carried> {
        let mut carried = Carried::default();
        Self::each(input, |id, _, raw| {
            carried.bytes += store.put_raw(&id, raw)?;
            carried.objects += 1;
            Ok(())
        })?;
        Ok(carried)
    }

    /// Read a pack through and hand `take` every object: its id, where its
    /// bytes lie, and the bytes. The names in its trees are checked first;
    /// the hash is `take`'s to check.
    pub(crate) fn each<R: Read>(
        input: &mut R,
        mut take: impl FnMut(ObjectId, Packed, &[u8]) -> Result<()>,
    ) -> Result<()> {
        let bad = |_| Area::Http.fail("the pack is cut short or malformed");
        let mut magic = [0u8; 4];
        input.read_exact(&mut magic).map_err(bad)?;
        if &magic != Magic::Srp1.bytes() {
            return Err(Area::Http.fail("not a speedrun pack"));
        }
        let mut offset = magic.len() as u64;
        let mut buf = Vec::new();
        loop {
            let mut id = [0u8; 32];
            input.read_exact(&mut id).map_err(bad)?;
            if id == [0u8; 32] {
                return Ok(());
            }
            let mut len = [0u8; 4];
            input.read_exact(&mut len).map_err(bad)?;
            offset += (id.len() + len.len()) as u64;
            // Grow with the bytes that arrive, never with what the header claims.
            let len = u64::from(u32::from_be_bytes(len));
            buf.clear();
            input
                .by_ref()
                .take(len)
                .read_to_end(&mut buf)
                .map_err(bad)?;
            if buf.len() as u64 != len {
                return Err(Area::Http.fail("the pack is cut short or malformed"));
            }
            Self::check_names(&buf)?;
            let len = buf.len();
            take(ObjectId::new(id), Packed { offset, len }, &buf)?;
            offset += len as u64;
        }
    }

    /// Refuse a tree whose entry names a checkout would follow out of its
    /// folder or into git's (`..`, `a/b`, `.git`), or that names one entry twice.
    fn check_names(raw: &[u8]) -> Result<()> {
        if raw.first() != Some(&b'T') {
            return Ok(());
        }
        let Ok(Object::Tree(entries)) = Object::decode(raw) else {
            return Err(Area::Http.fail("a tree in the pack is malformed"));
        };
        let mut seen = std::collections::HashSet::with_capacity(entries.len());
        for entry in &entries {
            let name = entry.name().as_str();
            let unsafe_name = name.is_empty()
                || name == "."
                || name == ".."
                || name.contains(['/', '\0'])
                || name.eq_ignore_ascii_case(".git");
            if unsafe_name || !seen.insert(name) {
                return Err(Area::Http.fail(format!("a tree in the pack names {name:?}")));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
