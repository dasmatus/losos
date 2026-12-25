//! The workbooks the service is working with, kept open between requests.
//!
//! The engine costs most when a file is opened, and it can stop the program
//! when several threads open and close one file all the time while another
//! program has it open too.

use super::store::{Store, WorkbookFile};
use losos_db::Connection;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How many workbooks stay open; the one unused for longest goes first.
enum Kept {
    Most = 16,
}

/// The folder of the workbooks, and the connections that keep some open.
#[derive(Clone)]
pub(crate) struct Shelf {
    root: PathBuf,
    kept: Arc<Mutex<Vec<(String, Connection)>>>,
}

impl From<PathBuf> for Shelf {
    fn from(root: PathBuf) -> Self {
        Self {
            root,
            kept: Arc::default(),
        }
    }
}

impl Deref for Shelf {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.root
    }
}

impl Shelf {
    /// Opens a workbook for one request, and leaves it open afterwards.
    pub(crate) fn open(&self, id: &str) -> Result<Store, String> {
        let store = Store::open(&self.root, id).inspect_err(|_| self.let_go(id))?;
        if !self.touch(id) {
            match WorkbookFile::of(&self.root, id)?.open() {
                Ok(conn) => self.keep(id, conn),
                // The request has what it needs all the same.
                Err(why) => tracing::warn!("workbook {id} was not kept open: {why}"),
            }
        }
        Ok(store)
    }

    fn kept(&self) -> MutexGuard<'_, Vec<(String, Connection)>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Marks a workbook as the last one used, if it is open.
    fn touch(&self, id: &str) -> bool {
        let mut kept = self.kept();
        let Some(at) = kept.iter().position(|(name, _)| name == id) else {
            return false;
        };
        kept[at..].rotate_left(1);
        true
    }

    /// Two requests can get here for one workbook; one connection is enough.
    fn keep(&self, id: &str, conn: Connection) {
        let mut kept = self.kept();
        kept.retain(|(name, _)| name != id);
        kept.push((id.to_string(), conn));
        if kept.len() > Kept::Most as usize {
            drop(kept.remove(0));
        }
    }

    fn let_go(&self, id: &str) {
        self.kept().retain(|(name, _)| name != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheets::store::create_workbook;

    #[test]
    fn a_workbook_stays_open_until_others_push_it_out() {
        let dir = tempfile::tempdir().unwrap();
        let shelf = Shelf::from(dir.path().to_path_buf());
        let ids: Vec<String> = (0..=Kept::Most as usize)
            .map(|n| create_workbook(&shelf, &format!("Book {n}")).unwrap().id)
            .collect();
        for id in &ids[..Kept::Most as usize] {
            shelf.open(id).unwrap();
        }
        // Used again, so the second one is now the oldest.
        shelf.open(&ids[0]).unwrap();
        shelf.open(ids.last().unwrap()).unwrap();
        let kept: Vec<String> = shelf.kept().iter().map(|(id, _)| id.clone()).collect();
        assert_eq!(kept.len(), Kept::Most as usize);
        assert!(kept.contains(&ids[0]));
        assert!(!kept.contains(&ids[1]));
    }

    #[test]
    fn a_workbook_that_is_gone_is_let_go() {
        let dir = tempfile::tempdir().unwrap();
        let shelf = Shelf::from(dir.path().to_path_buf());
        let id = create_workbook(&shelf, "Gone").unwrap().id;
        shelf.open(&id).unwrap();
        std::fs::remove_file(dir.path().join(format!("{id}.db"))).unwrap();
        assert!(shelf.open(&id).is_err());
        assert_eq!(shelf.kept().len(), 0);
    }
}
