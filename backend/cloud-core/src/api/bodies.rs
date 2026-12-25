//! What the calls that change files are sent.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// A new folder.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct PathBody {
    path: String,
}

/// A move or a copy.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct FromTo {
    from: String,
    to: String,
    #[serde(default)]
    overwrite: bool,
}

/// The files to delete.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct Paths {
    paths: Vec<String>,
}

#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct Favorite {
    path: String,
    favorite: bool,
}

/// The version to restore.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct VersionRef {
    id: i64,
    mtime: i64,
}
