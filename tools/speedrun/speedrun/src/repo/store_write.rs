//! Writing objects: fanout dirs, temp files, the rename that publishes.

use super::{EpochTime, FsStore, Hex};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub(crate) trait HexBuf {
    /// Hex form of an id in a stack buffer (see `path_for`).
    fn hex_buf(&self) -> [u8; 64];
}

impl HexBuf for ObjectId {
    fn hex_buf(&self) -> [u8; 64] {
        let mut buf = [0u8; 64];
        for (i, b) in self.0.iter().enumerate() {
            buf[2 * i] = (b >> 4).hex_digit() as u8;
            buf[2 * i + 1] = (b & 0xf).hex_digit() as u8;
        }
        buf
    }
}

pub(crate) trait WriteParts {
    /// Write all of `parts` with as few syscalls as the parts allow:
    /// one part is one `write`, the two-part chunk case (tag + payload)
    /// is one `writev`, anything else falls back to per-part writes.
    /// A short `writev` advances the slice list and retries, exactly
    /// like `write_all` loops on a short `write`.
    fn write_parts(&mut self, parts: &[&[u8]]) -> std::io::Result<()>;
}

impl WriteParts for std::fs::File {
    fn write_parts(&mut self, parts: &[&[u8]]) -> std::io::Result<()> {
        use std::io::Write as _;
        match parts {
            [only] => self.write_all(only),
            [a, b] => {
                let mut bufs = [std::io::IoSlice::new(a), std::io::IoSlice::new(b)];
                let mut rest: &mut [std::io::IoSlice] = &mut bufs;
                while !rest.is_empty() {
                    let n = self.write_vectored(rest)?;
                    if n == 0 {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::WriteZero,
                            "failed to write whole buffer",
                        ));
                    }
                    std::io::IoSlice::advance_slices(&mut rest, n);
                }
                Ok(())
            }
            _ => {
                for part in parts {
                    self.write_all(part)?;
                }
                Ok(())
            }
        }
    }
}

// Writing objects: fanout dirs, temp files, the rename that publishes.
impl FsStore {
    pub fn path_for(&self, id: &ObjectId) -> PathBuf {
        // Hex into a stack buffer: this runs per object per store
        // operation, and a String + format! per call adds up.
        let buf = id.hex_buf();
        self.objects_dir
            .join(std::ffi::OsStr::from_bytes(&buf[..2]))
            .join(std::ffi::OsStr::from_bytes(&buf[2..]))
    }

    /// The fanout dir for `id`, created once per process and joined from the
    /// precomputed hex (no per-object `create_dir_all` or path rebuilds).
    pub(crate) fn fanout_dir(&mut self, id: &ObjectId, hex: &[u8; 64]) -> PathBuf {
        use std::os::unix::ffi::OsStrExt;
        let parent = self
            .objects_dir
            .join(std::ffi::OsStr::from_bytes(&hex[..2]));
        if !self.dirs_seen[id.0[0] as usize] {
            let _ = fs::create_dir_all(&parent);
            self.dirs_seen[id.0[0] as usize] = true;
        }
        parent
    }

    fn tmp_path(&mut self, parent: &Path) -> PathBuf {
        self.tmp_seq += 1;
        parent.join(format!(
            ".tmp-{:x}-{}-{}",
            self.tmp_token, self.tmp_seq, self.pid
        ))
    }

    /// Write `parts` to a fresh tmp file in `parent` (`create_new`, so
    /// a collision retries with the next sequence instead of
    /// truncating someone else's tmp), returning its path.
    pub(crate) fn write_tmp(
        &mut self,
        parent: &Path,
        parts: &[&[u8]],
    ) -> speedrun_core::Result<PathBuf> {
        for _ in 0..8 {
            let tmp = self.tmp_path(parent);
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)
            {
                Ok(mut f) => {
                    f.write_parts(parts)
                        .map_err(|e| speedrun_core::Error::Io(e.to_string()))?;
                    return Ok(tmp);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    // Taken: try the next name.
                }
                Err(e) => return Err(speedrun_core::Error::Io(e.to_string())),
            }
        }
        Err(speedrun_core::Error::Io("tmp name collision".into()))
    }

    pub(crate) fn publish(
        &mut self,
        path: &Path,
        id: ObjectId,
        tmp: &Path,
    ) -> speedrun_core::Result<ObjectId> {
        match fs::rename(tmp, path) {
            Ok(()) => {
                self.insert_present(id);
                Ok(id)
            }
            Err(e) => {
                let _ = fs::remove_file(tmp);
                if path.exists() {
                    self.insert_present(id);
                    Ok(id)
                } else {
                    Err(speedrun_core::Error::Io(e.to_string()))
                }
            }
        }
    }

    /// tmp+rename publish of `parts` under `id`. The caller has
    /// already done the presence check (present-set or stat), so
    /// this always writes: on a raced duplicate the rename simply
    /// replaces identical content-addressed bytes atomically.
    pub(crate) fn publish_parts(
        &mut self,
        id: &ObjectId,
        parts: &[&[u8]],
    ) -> speedrun_core::Result<ObjectId> {
        use std::os::unix::ffi::OsStrExt;
        let hex = id.hex_buf();
        let parent = self.fanout_dir(id, &hex);
        let path = parent.join(std::ffi::OsStr::from_bytes(&hex[2..]));
        let tmp = self.write_tmp(&parent, parts)?;
        self.publish(&path, *id, &tmp)
    }

    /// Store an object whose id the caller already computed (scan
    /// workers and tree plans know theirs; re-hashing it here was
    /// pure waste). Chunks never materialize an encoded copy.
    pub fn put_known(&mut self, id: ObjectId, object: &Object) -> speedrun_core::Result<ObjectId> {
        if self.is_present(&id) {
            return Ok(id);
        }
        if let Object::Chunk(bytes) = object {
            self.publish_parts(&id, &[b"C", bytes])
        } else {
            let bytes = object.encode();
            self.publish_parts(&id, &[&bytes])
        }
    }

    /// A per-process token that keeps temp file names apart.
    pub(crate) fn tmp_token() -> u64 {
        let mut buf = [0u8; 8];
        if let Ok(mut f) = fs::File::open("/dev/urandom") {
            use std::io::Read as _;
            if f.read_exact(&mut buf).is_ok() {
                return u64::from_le_bytes(buf);
            }
        }
        // Only the low 64 bits seed the token.
        let nanos = u64::try_from(SystemTime::now().epoch_nanos() & u128::from(u64::MAX))
            .unwrap_or_default();
        nanos ^ (u64::from(std::process::id()) << 32) ^ 0x9e37_79b9_7f4a_7c15
    }
}
