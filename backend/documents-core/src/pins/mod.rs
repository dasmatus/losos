//! What the sidebar's pin picker looks things up in: a folder or a search of
//! LosOS Cloud, and the owner's repositories on LosOS Repos. The request
//! bytes and the reading of the answers are here; the socket is the caller's.
//! `CardDAV` and app-password requests to LosOS Cloud take the same road.

mod answer;
mod bodies;
mod books;
mod entities;
mod head;
mod limits;
mod listing;
mod paths;
mod query;
mod repos;
mod request;
#[cfg(test)]
mod tests;

pub use answer::CloudAnswer;
pub use books::CardAnswer;
pub use head::Client;
pub use limits::PinLimit;
pub use listing::Entry;
pub use paths::DavPath;
pub use query::{Asked, Invalid};
pub use repos::RepoRows;
pub use request::{CloudRequest, CloudWrite};
