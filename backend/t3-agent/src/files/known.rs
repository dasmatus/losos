//! What both ends last had, path by path.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use losos_t3_core::{Content, FilePath, Manifest, Stamp};

/// What both ends agree a path is.
#[derive(Clone)]
pub(crate) struct Record {
    stamp: Stamp,
    content: Option<Content>,
    hot: bool,
}

impl Record {
    pub(crate) fn new(stamp: Stamp, content: Option<Content>) -> Self {
        Self {
            stamp,
            content,
            hot: false,
        }
    }

    /// Of a file that was read when `now` was the time. Changed that same
    /// moment, it can change again and keep its size and its time.
    pub(crate) fn read_at(stamp: Stamp, content: Option<Content>, now: SystemTime) -> Self {
        let changed = stamp
            .changed()
            .and_then(|changed| u64::try_from(changed).ok())
            .map(|changed| SystemTime::UNIX_EPOCH + Duration::from_nanos(changed));
        let still = Duration::from_millis(50);
        let hot = changed.is_some_and(|changed| {
            now.duration_since(changed)
                .map_or(true, |since| since < still)
        });
        Self {
            stamp,
            content,
            hot,
        }
    }

    pub(crate) fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    pub(crate) fn content(&self) -> Option<&Content> {
        self.content.as_ref()
    }

    /// The same, once its content was looked at again.
    pub(crate) fn settled(self) -> Self {
        Self { hot: false, ..self }
    }

    /// Whether the same stamp may still hide another content.
    pub(crate) fn is_hot(&self) -> bool {
        self.hot
    }
}

/// Every path both ends agree on.
#[derive(Default)]
pub(crate) struct Known(BTreeMap<FilePath, Record>);

impl Known {
    pub(crate) fn add(&mut self, manifest: &Manifest, now: SystemTime) {
        for (path, stamp) in manifest.each() {
            let record = Record::read_at(stamp.clone(), None, now);
            self.0.insert(path.clone(), record);
        }
    }

    pub(crate) fn get(&self, path: &FilePath) -> Option<&Record> {
        self.0.get(path)
    }

    pub(crate) fn stamp(&self, path: &FilePath) -> Option<&Stamp> {
        self.get(path).map(Record::stamp)
    }

    pub(crate) fn set(&mut self, path: &FilePath, record: Option<Record>) {
        match record {
            Some(record) => self.0.insert(path.clone(), record),
            None => self.0.remove(path),
        };
    }

    pub(crate) fn paths(&self) -> impl Iterator<Item = &FilePath> {
        self.0.keys()
    }

    /// The paths in a folder and in the folders in it.
    pub(crate) fn below(&self, folder: &FilePath) -> Vec<FilePath> {
        self.0
            .range(folder.clone()..)
            .map(|(path, _)| path)
            .take_while(|path| path.bytes().starts_with(folder.bytes()))
            .filter(|path| folder.within(path).is_some())
            .cloned()
            .collect()
    }
}
