//! The person to `SimpleX` user id map in lososd's state folder.

use std::path::PathBuf;

use losos_secure_chat_core::{Error, Users};

/// One JSON file, mode 0600.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct UsersFile(PathBuf);

impl Users for UsersFile {
    fn load(&self) -> Result<Option<String>, Error> {
        match std::fs::read_to_string(&self.0) {
            Ok(text) => Ok(Some(text)),
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(Error::Storage),
        }
    }

    fn keep(&self, document: &[u8]) -> Result<(), Error> {
        crate::io_backend::atomic_write_secret(&self.0, document).map_err(|_| Error::Storage)
    }
}
