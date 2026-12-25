//! Read-ahead hints: the objects a command read last time, kept so a cold
//! run can fetch them on a few threads instead of one disk trip at a time.

use super::{FsStore, HexBuf};
use crate::error::Result;
use speedrun_core::ObjectId;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// Most ids a hint file keeps.
#[derive(Clone, Copy)]
pub(crate) enum HintLimit {
    Ids = 256,
}

pub(crate) trait ReadHint {
    /// The ids in the hint file: only a list of files to read ahead, so a
    /// stale or broken one costs a few reads and never changes the output.
    fn read_hint(&self) -> Vec<ObjectId>;

    /// Replace the hint file; a read-only repository silently keeps none.
    fn write_hint(&self, ids: &[ObjectId]);
}

impl ReadHint for Path {
    fn read_hint(&self) -> Vec<ObjectId> {
        std::fs::read_to_string(self)
            .unwrap_or_default()
            .lines()
            .take(HintLimit::Ids as usize)
            .map_while(|line| ObjectId::from_hex(line).ok())
            .collect()
    }

    fn write_hint(&self, ids: &[ObjectId]) {
        let mut text = String::with_capacity(ids.len() * 65);
        for id in ids.iter().take(HintLimit::Ids as usize) {
            text.push_str(&id.to_hex());
            text.push('\n');
        }
        let tmp = self.with_extension(format!("tmp{}", std::process::id()));
        if std::fs::write(&tmp, text).is_err() || std::fs::rename(&tmp, self).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

/// Which of a hint's ids a command reads ahead.
pub(crate) enum HintUse {
    /// The ids after the first, when the first is this one (diff's head).
    After(ObjectId),
    /// The first so many ids (the commits log is about to print).
    First(usize),
}

impl HintUse {
    fn chosen<'a>(&self, hint: &'a [ObjectId]) -> &'a [ObjectId] {
        match self {
            HintUse::After(key) if hint.first() == Some(key) => &hint[1..],
            HintUse::After(_) => &[],
            HintUse::First(n) => &hint[..hint.len().min(*n)],
        }
    }
}

pub(crate) trait ObjectFiles {
    /// The file of object `id` under this objects directory.
    fn object_path(&self, id: &ObjectId) -> PathBuf;

    /// Read `ids`' files on a few threads so a walk that must go one
    /// object at a time finds them in the page cache. Each object is a
    /// file of its own, so on a cold cache each is its own disk trip.
    fn warm_objects(&self, ids: &[ObjectId]);
}

impl ObjectFiles for Path {
    fn object_path(&self, id: &ObjectId) -> PathBuf {
        let buf = id.hex_buf();
        self.join(std::ffi::OsStr::from_bytes(&buf[..2]))
            .join(std::ffi::OsStr::from_bytes(&buf[2..]))
    }

    fn warm_objects(&self, ids: &[ObjectId]) {
        if ids.len() < 2 {
            return;
        }
        let workers = ids.len().min(8);
        std::thread::scope(|scope| {
            for w in 0..workers {
                scope.spawn(move || {
                    for id in ids.iter().skip(w).step_by(workers) {
                        let _ = std::fs::read(self.object_path(id));
                    }
                });
            }
        });
    }
}

impl FsStore {
    /// Read the hint at `hint_path`, warm the ids `chosen` picks from it,
    /// then run `work`. Returns the work's result and the hint. (Reading the
    /// hint on a thread beside the work measured slower: the two contend.)
    pub(crate) fn read_ahead_then<T>(
        &mut self,
        hint_path: &Path,
        chosen: &HintUse,
        work: impl FnOnce(&mut FsStore) -> Result<T>,
    ) -> Result<(T, Vec<ObjectId>)> {
        let hint = hint_path.read_hint();
        self.objects_dir().warm_objects(chosen.chosen(&hint));
        work(self).map(|t| (t, hint))
    }

    /// Start keeping the id of every object read, for a hint.
    pub(crate) fn record_reads(&mut self) {
        self.set_reads(Some(Vec::new()));
    }

    /// The ids read since `record_reads`, in order.
    pub(crate) fn take_reads(&mut self) -> Vec<ObjectId> {
        self.reads_mut().take().unwrap_or_default()
    }

    pub(crate) fn note_read(&mut self, id: &ObjectId) {
        if let Some(reads) = self.reads_mut() {
            reads.push(*id);
        }
    }
}
