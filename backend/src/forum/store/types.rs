use super::{Connection, Mutex};

pub use losos_forum_core::records::*;

#[derive(losos_fields::Fields)]
#[fields(get, new)]
pub struct Store {
    conn: Mutex<Connection>,
}
