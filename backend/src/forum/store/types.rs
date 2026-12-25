use super::{Connection, Mutex};

pub use losos_forum_core::records::*;

pub struct Store {
    pub(super) conn: Mutex<Connection>,
}
