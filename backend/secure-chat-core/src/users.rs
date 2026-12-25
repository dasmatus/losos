//! Which `SimpleX` user is whose.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Error;

/// Where the person to `SimpleX` user id map is kept.
pub trait Users: Send {
    /// The document, or `None` when nothing was kept yet.
    ///
    /// # Errors
    /// [`Error::Storage`] when it is there and cannot be read.
    fn load(&self) -> Result<Option<String>, Error>;

    /// Keep `document` in place of the one there.
    ///
    /// # Errors
    /// [`Error::Storage`] when it cannot be written.
    fn keep(&self, document: &[u8]) -> Result<(), Error>;
}

/// The map itself, a JSON object from name to id.
#[derive(Debug, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), get, edit)]
pub(crate) struct UserMap(BTreeMap<String, i64>);

impl UserMap {
    /// The map kept in `users`; empty when there is none or it is blank.
    pub(crate) fn load(users: &impl Users) -> Result<Self, Error> {
        let text = users.load()?.unwrap_or_default();
        if text.trim().is_empty() {
            return Ok(Self::default());
        }
        let map = serde_json::from_str(&text).map_err(|_| Error::Storage)?;
        Ok(Self(map))
    }

    pub(crate) fn keep(&self, users: &impl Users) -> Result<(), Error> {
        let document: Vec<u8> = serde_json::to_vec(&self.0).map_err(|_| Error::Storage)?;
        users.keep(&document)
    }
}
