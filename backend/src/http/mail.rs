//! LosOS Mail's routes: everyone reads their own mail, and only that.

// Every route is `signed-in` in sections.json: each call is made as the
// person LosOS Login signed in (`crate::mail`). The spare key and a managing
// edge are nobody, so they have no mailbox.

pub(super) mod files;
pub(super) mod html;
pub(super) mod keys;
pub(super) mod person;
pub(super) mod read;
pub(super) mod write;
