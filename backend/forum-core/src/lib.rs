//! The rules of LosOS Forum and the blogs: records, checks on what people
//! write, the pages' words and the `ActivityPub` documents. The database,
//! the web server and the calls to other servers are `backend/src/forum`.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod activity;
pub mod activitypub;
pub mod error;
pub mod feed;
pub mod forms;
pub mod gate;
pub mod limits;
pub mod outcome;
pub mod records;
pub mod reference;
pub mod request;
pub mod retry;
pub mod rights;
pub mod text;
pub mod times;
