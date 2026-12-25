//! The JSON API under `/cloud/api/`: its paths, its query and the bodies
//! of its calls.

mod bodies;
mod lists;
mod query;

pub use bodies::{Favorite, FromTo, PathBody, Paths, VersionRef};
pub use lists::{Lists, Media};
pub use query::{Path, Query};
