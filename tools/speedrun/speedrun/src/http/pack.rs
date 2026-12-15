//! SRP1 packs: per object its id, a u32 length and its stored bytes.

use std::io::{Read, Write};

use speedrun_core::hash::ObjectId;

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
            buf.resize(u32::from_be_bytes(len) as usize, 0);
            input.read_exact(&mut buf).map_err(bad)?;
            carried.bytes += store.put_raw(&ObjectId(id), &buf)?;
            carried.objects += 1;
        }
    }
}
