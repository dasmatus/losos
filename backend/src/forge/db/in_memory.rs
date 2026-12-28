//! A store for the tests, in no file.

use super::*;

impl Store {
    pub(crate) fn in_memory() -> anyhow::Result<Store> {
        Store::init(Connection::open_in_memory()?)
    }
}
