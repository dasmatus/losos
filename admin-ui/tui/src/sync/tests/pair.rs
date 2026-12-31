//! A folder on the disk beside a small cloud.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use super::cloud::Cloud;
use crate::sync::{Folder, Pass, Report, Status, Watch};

/// A folder and a cloud, and passes between them.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(super) struct Pair {
    dir: tempfile::TempDir,
    cloud: Cloud,
}

impl Pair {
    pub(super) fn new() -> Pair {
        Pair {
            dir: tempfile::tempdir().unwrap(),
            cloud: Cloud::open(),
        }
    }

    /// The same in a folder of `parent`: Windows shows none of a temporary
    /// folder's in File Explorer.
    #[cfg(windows)]
    pub(super) fn beside(parent: &std::path::Path) -> Pair {
        Pair {
            dir: tempfile::tempdir_in(parent).unwrap(),
            cloud: Cloud::open(),
        }
    }

    pub(super) fn at(&self, path: &str) -> PathBuf {
        self.dir.path().join("LosOS").join(path)
    }

    pub(super) fn folder(&self) -> Folder {
        let home = self.dir.path().display().to_string();
        let env = HashMap::from([("HOME".to_string(), home)]);
        Folder::of(self.cloud.url(), &env, None).unwrap()
    }

    pub(super) fn sync(&self) -> crate::problem::Result<Report> {
        self.sync_seeing(|_| {})
    }

    pub(super) fn sync_seeing(&self, seen: impl FnMut(&Status)) -> crate::problem::Result<Report> {
        Pass::build()
            .folder(&self.folder())
            .credential(&self.cloud.credential())
            .pin(None)
            .device("thinkpad")
            .done()
            .settle(seen)
    }

    /// Pass after pass until the folder is no longer wanted.
    pub(super) fn watch(&self, seen: impl FnMut(&Status)) {
        let (folder, credential) = (self.folder(), self.cloud.credential());
        let pass = Pass::build()
            .folder(&folder)
            .credential(&credential)
            .pin(None)
            .device("thinkpad")
            .done();
        Watch::new(pass).run(|| true, seen).unwrap();
    }

    pub(super) fn write(&self, path: &str, text: &str) {
        fs::create_dir_all(self.at(path).parent().unwrap()).unwrap();
        fs::write(self.at(path), text).unwrap();
    }

    pub(super) fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.at(path)).ok()
    }

    pub(super) fn set(&self, path: &str, text: &str) {
        self.cloud.shelf().put(path, Ok(Some(text.as_bytes())));
    }

    pub(super) fn there(&self, path: &str) -> Option<String> {
        self.cloud.shelf().text(path)
    }

    /// The second copies of `stem` here.
    pub(super) fn copies(&self, stem: &str) -> Vec<String> {
        let named = |name: &String| name.starts_with(&format!("{stem} (thinkpad "));
        let inside = fs::read_dir(self.at("")).unwrap().flatten();
        inside
            .map(|entry| entry.file_name().into_string().unwrap())
            .filter(named)
            .collect()
    }
}
