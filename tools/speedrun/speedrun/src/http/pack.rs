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
#[derive(Clone, Copy, Default)]
pub(super) struct Carried {
    pub(super) objects: usize,
    pub(super) bytes: u64,
}

pub(super) struct Pack;

impl Pack {
    /// Write the objects of `plan`, in order; returns the bytes sent.
    pub(super) fn write<W: Write>(store: &FsStore, plan: &[ObjectId], out: &mut W) -> Result<u64> {
        out.write_all(Magic::Srp1.bytes())?;
        let mut bytes = 0u64;
        for id in plan {
            let missing = || Area::Http.fail(format!("object {} is missing", id.short()));
            let raw = store.raw_bytes(id)?.ok_or_else(missing)?;
            let len = u32::try_from(raw.len())
                .map_err(|_| Area::Http.fail(format!("object {} is too big", id.short())))?;
            out.write_all(&id.0)?;
            out.write_all(&len.to_be_bytes())?;
            out.write_all(&raw)?;
            bytes += u64::from(len);
        }
        out.write_all(&[0u8; 32])?;
        Ok(bytes)
    }

    /// Read a pack into `store`, checking every object's hash.
    pub(super) fn read<R: Read>(store: &mut FsStore, input: &mut R) -> Result<Carried> {
        let bad = |_| Area::Http.fail("the pack is cut short or malformed");
        let mut magic = [0u8; 4];
        input.read_exact(&mut magic).map_err(bad)?;
        if &magic != Magic::Srp1.bytes() {
            return Err(Area::Http.fail("not a speedrun pack"));
        }
        let mut carried = Carried::default();
        let mut buf = Vec::new();
        loop {
            let mut id = [0u8; 32];
            input.read_exact(&mut id).map_err(bad)?;
            if id == [0u8; 32] {
                return Ok(carried);
            }
            let mut len = [0u8; 4];
            input.read_exact(&mut len).map_err(bad)?;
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
            carried.bytes += store.put_raw(&ObjectId(id), &buf)?;
            carried.objects += 1;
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
            let name = entry.name.as_str();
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
mod tests {
    use super::Pack;
    use speedrun_core::hash::ObjectId;
    use speedrun_core::object::{Object, TreeEntry};

    fn tree(names: &[&str]) -> Vec<u8> {
        let entry = |name: &&str| TreeEntry {
            name: (*name).to_string(),
            mode: speedrun_core::object::Mode::File,
            id: ObjectId([7; 32]),
        };
        Object::Tree(names.iter().map(entry).collect()).encode()
    }

    #[test]
    fn a_tree_may_not_lead_a_checkout_out_of_its_folder() {
        assert!(Pack::check_names(&tree(&["README.md", "src", ".gitignore"])).is_ok());
        for bad in [
            &[".."][..],
            &["."],
            &[""],
            &["a/b"],
            &[".git"],
            &[".GIT"],
            &["x", "x"],
        ] {
            assert!(Pack::check_names(&tree(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_header_that_claims_gigabytes_holds_only_what_arrived() {
        let dir = std::env::temp_dir().join(format!("srp1-claim-{}", std::process::id()));
        let mut store = crate::repo::FsStore::new_known_empty(&dir);
        let mut pack = b"SRP1".to_vec();
        pack.extend([1u8; 32]);
        pack.extend(u32::MAX.to_be_bytes());
        pack.extend(b"abc");
        assert!(Pack::read(&mut store, &mut pack.as_slice()).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
