//! Reading objects back, copying them between stores, listing them.

use super::*;
use crate::error::Result;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use speedrun_core::store::Store;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

// Objects as stored bytes: reading them and copying them between stores.
impl FsStore {
    /// Raw stored bytes (the encoded form `put` wrote), for verify:
    /// the id is defined as the hash of exactly these bytes, so
    /// checking needs no decode+re-encode round trip.
    pub fn raw_bytes(&self, id: &ObjectId) -> Result<Option<Vec<u8>>> {
        match fs::read(self.path_for(id)) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Stored size without reading the object.
    pub fn object_len(&self, id: &ObjectId) -> u64 {
        fs::metadata(self.path_for(id))
            .map(|m| m.len())
            .unwrap_or(0)
    }

    /// Copy one object file verbatim to `dst` (sync transfers): no
    /// decode, no encode, one hash to verify while reading. Returns
    /// the bytes sent, 0 when `dst` already had the object. `dst` gains the object only via tmp+rename.
    pub fn copy_raw_to(&mut self, id: &ObjectId, dst: &mut FsStore) -> speedrun_core::Result<u64> {
        let src_path = self.path_for(id);
        let bytes = fs::read(&src_path).map_err(|e| speedrun_core::Error::Io(e.to_string()))?;
        if ObjectId::from_bytes(&bytes) != *id {
            return Err(speedrun_core::Error::Io(format!(
                "object {} failed its hash check in the source store",
                id.to_hex()
            )));
        }
        let len = bytes.len() as u64;
        // Seeded destination: trust the set. Unseeded: stat (never
        // force a scan here; copy workers share a seeded base via
        // with_shared_present instead).
        let known_present = match &dst.present {
            Some(p) if p.buckets[id.0[0] as usize] => p.contains(id),
            _ => dst.path_for(id).exists(),
        };
        if known_present {
            // Nothing crosses: the destination had it.
            return Ok(0);
        }
        use std::os::unix::ffi::OsStrExt;
        let hex = hex_buf(id);
        let parent = dst.fanout_dir(id, &hex);
        let path = parent.join(std::ffi::OsStr::from_bytes(&hex[2..]));
        let tmp = dst.write_tmp(&parent, &[&bytes])?;
        dst.publish(&path, *id, tmp)?;
        Ok(len)
    }
}

/// The ids stored in one fanout dir of `objects_dir`.
pub(crate) fn scan_bucket(objects_dir: &Path, bucket: u8, out: &mut HashSet<ObjectId>) {
    use std::os::unix::ffi::OsStrExt;
    let dir_b = [
        HEX_DIGITS[(bucket >> 4) as usize],
        HEX_DIGITS[(bucket & 0xf) as usize],
    ];
    let Ok(rd) = fs::read_dir(objects_dir.join(std::ffi::OsStr::from_bytes(&dir_b))) else {
        return;
    };
    for f in rd.flatten() {
        let name = f.file_name();
        let name_b = name.as_os_str().as_bytes();
        // Object names are 62 hex digits; tmp files start with a dot.
        if name_b.len() != 62 || !f.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        if let Ok(id) = ObjectId::from_hex_parts(&dir_b, name_b) {
            out.insert(id);
        }
    }
}

pub(crate) const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

impl Store for FsStore {
    fn get(&mut self, id: &ObjectId) -> speedrun_core::Result<Option<Object>> {
        let path = self.path_for(id);
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(Object::decode(&bytes)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(speedrun_core::Error::Io(e.to_string())),
        }
    }

    fn get_shallow(
        &mut self,
        id: &ObjectId,
    ) -> speedrun_core::Result<Option<speedrun_core::store::Shallow>> {
        use speedrun_core::store::Shallow;
        use std::io::{Read as _, Seek as _, SeekFrom};
        let path = self.path_for(id);
        let mut f = match fs::File::open(&path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(speedrun_core::Error::Io(e.to_string())),
        };
        let mut tag = [0u8; 1];
        match f.read_exact(&mut tag) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                return Err(speedrun_core::Error::Corrupt("empty object"));
            }
            Err(e) => return Err(speedrun_core::Error::Io(e.to_string())),
        }
        if tag[0] == b'C' {
            // Traversals only need "this is a chunk leaf": never
            // read the payload they are about to discard.
            return Ok(Some(Shallow::Chunk));
        }
        f.seek(SeekFrom::Start(0))
            .map_err(|e| speedrun_core::Error::Io(e.to_string()))?;
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes)
            .map_err(|e| speedrun_core::Error::Io(e.to_string()))?;
        Ok(Some(Shallow::Full(Object::decode(&bytes)?)))
    }

    fn has(&mut self, id: &ObjectId) -> speedrun_core::Result<bool> {
        Ok(self.is_present(id))
    }

    fn put_known(&mut self, id: ObjectId, object: &Object) -> speedrun_core::Result<ObjectId> {
        FsStore::put_known(self, id, object)
    }

    /// Borrowed-parts fast path for the blob-building hot path.
    /// The trait default hashes, probes `has`, then clones the
    /// chunk into an `Object` and probes again in `put_known`;
    /// here the tag+payload go straight to the tmp file under the
    /// one present-set probe (the clone alone was a 4 KiB copy and
    /// an allocation per chunk on the import path).
    fn put_chunk(&mut self, bytes: &[u8]) -> speedrun_core::Result<ObjectId> {
        let id = speedrun_core::chunk::chunk_id(bytes);
        if self.is_present(&id) {
            return Ok(id);
        }
        self.publish_parts(&id, &[b"C", bytes])
    }

    fn put(&mut self, object: &Object) -> speedrun_core::Result<ObjectId> {
        // Chunks: hash in place (Object::id), exists-check by id,
        // write tag+payload with no encoded copy. Other kinds are
        // small: encode once, hash the buffer, same publish path.
        if let Object::Chunk(bytes) = object {
            let id = object.id();
            if self.is_present(&id) {
                return Ok(id);
            }
            return self.publish_parts(&id, &[b"C", bytes]);
        }
        let bytes = object.encode();
        let id = ObjectId::from_bytes(&bytes);
        if self.is_present(&id) {
            return Ok(id);
        }
        self.publish_parts(&id, &[&bytes])
    }
}
