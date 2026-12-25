//! What the calls that change files are sent.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// A new folder.
#[derive(Debug, Deserialize)]
pub struct PathBody {
    pub path: String,
}

/// A move or a copy.
#[derive(Debug, Deserialize)]
pub struct FromTo {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub overwrite: bool,
}

/// The files to delete.
#[derive(Debug, Deserialize)]
pub struct Paths {
    pub paths: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Favorite {
    pub path: String,
    pub favorite: bool,
}

/// The version to restore.
#[derive(Debug, Deserialize)]
pub struct VersionRef {
    pub id: i64,
    pub mtime: i64,
}
