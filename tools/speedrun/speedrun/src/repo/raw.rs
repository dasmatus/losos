//! Objects that arrive already encoded, as a sync over HTTP sends them.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

use speedrun_core::hash::ObjectId;

use super::{FsStore, HexBuf};
use crate::error::{Fail, Result};

impl FsStore {
    /// Store an object received as its encoded bytes, refusing bytes
    /// that do not hash to `id`; returns the byte count.
    pub(crate) fn put_raw(&mut self, id: &ObjectId, bytes: &[u8]) -> Result<u64> {
        if ObjectId::from_bytes(bytes) != *id {
            return Err(Fail::new(
                "speedrun::corrupt-transfer",
                format!("object {} failed its hash check on arrival", id.to_hex()),
            ));
        }
        if self.path_for(id).exists() {
            return Ok(bytes.len() as u64);
        }
        let hex = id.hex_buf();
        let parent = self.fanout_dir(id, &hex);
        let path = parent.join(OsStr::from_bytes(&hex[2..]));
        let tmp = self.write_tmp(&parent, &[bytes])?;
        self.publish(&path, *id, &tmp)?;
        Ok(bytes.len() as u64)
    }
}
