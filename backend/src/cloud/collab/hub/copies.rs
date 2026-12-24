//! The copies this box keeps of documents other boxes share with it.

use super::{Doc, DocKey, Hub};
use crate::cloud::collab::store::FileId;
use std::io;
use std::sync::Arc;

impl Hub {
    /// Save a copy, unless its share was taken back while the save waited.
    /// [`Hub::drop_copies`] takes the copy out of the open documents before
    /// it deletes the file, so holding those here keeps a late save from
    /// putting the file back.
    pub(super) fn save_copy(&self, doc: &Arc<Doc>, state: &[u8]) -> io::Result<()> {
        let docs = self.docs();
        if docs
            .get(&doc.key)
            .is_some_and(|open| Arc::ptr_eq(open, doc))
        {
            self.write_state(&doc.key, state, None)?;
        }
        drop(docs);
        Ok(())
    }

    /// The owner's file ids of every copy this box keeps for a share.
    pub fn copies_of(&self, share: &str) -> Vec<FileId> {
        let prefix = format!("c{share}-");
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                name.strip_prefix(&prefix)?
                    .strip_suffix(".ydoc")?
                    .parse()
                    .ok()
            })
            .collect()
    }

    /// Forget every copy of a share: it was taken back. What was in them is
    /// gone from this box.
    pub fn drop_copies(&self, share: &str) {
        let mut files = self.copies_of(share);
        files.extend(self.docs().keys().filter_map(|k| match k {
            DocKey::Copy(s, f) if s == share => Some(*f),
            _ => None,
        }));
        for f in files {
            let key = DocKey::Copy(share.to_string(), f);
            if let Some(doc) = self.docs().remove(&key) {
                doc.room.close_all();
            }
            let _ = std::fs::remove_file(self.path(&key, "ydoc"));
        }
    }
}
