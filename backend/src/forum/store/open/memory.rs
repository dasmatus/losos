use super::{Connection, Result, Store};

impl Store {
    /// A store that lives only as long as the process, for tests.
    pub(crate) fn memory() -> Result<Store> {
        Store::init(Connection::open_in_memory()?)
    }
}
