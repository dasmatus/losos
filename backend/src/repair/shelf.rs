//! `repair.json`: the attempts and the limits, kept over a restart.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use losos_repair_core::Book;

/// The book in memory, and its file.
pub(super) struct Shelf {
    path: PathBuf,
    book: Mutex<Book>,
}

impl Shelf {
    /// A file that does not read starts a new book.
    pub(super) fn open(path: PathBuf) -> Self {
        let kept = std::fs::read(&path).ok();
        let book = kept.and_then(|raw| {
            serde_json::from_slice(&raw)
                .inspect_err(|error| tracing::warn!(%error, "repair.json does not read"))
                .ok()
        });
        Self {
            path,
            book: Mutex::new(book.unwrap_or_default()),
        }
    }

    pub(super) fn with<T>(&self, with: impl FnOnce(&mut Book) -> T) -> T {
        let mut book = self.book.lock().unwrap_or_else(PoisonError::into_inner);
        let before = book.clone();
        let answer = with(&mut book);
        if *book != before {
            let raw = serde_json::to_vec(&*book).unwrap_or_default();
            if let Err(error) = crate::io_backend::atomic_write_secret(&self.path, &raw) {
                tracing::error!(?error, "repair.json could not be written");
            }
        }
        answer
    }
}
