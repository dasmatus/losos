//! Files in a folder no other app can open, as Android gives each app.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::{unavailable, Attributes, Item, Keychain};
use crate::problem::Result;

/// One file for each set of attributes.
pub struct PrivateFiles {
    folder: PathBuf,
}

impl PrivateFiles {
    #[must_use]
    pub fn new(folder: &Path) -> PrivateFiles {
        PrivateFiles {
            folder: folder.join("kept"),
        }
    }

    fn at(&self, attributes: Attributes<'_>) -> PathBuf {
        let mut hash = Sha256::new();
        for (name, value) in attributes {
            hash.update(format!("{name}={value}\n"));
        }
        self.folder.join(hex::encode(hash.finalize()))
    }
}

impl Keychain for PrivateFiles {
    fn store(&self, attributes: Attributes<'_>, _label: &str, secret: &str) -> Result<()> {
        fs::create_dir_all(&self.folder)
            .and_then(|()| fs::write(self.at(attributes), secret))
            .map_err(|error| unavailable(&error.to_string()))
    }

    fn lookup(&self, attributes: Attributes<'_>) -> Result<Option<String>> {
        match fs::read_to_string(self.at(attributes)) {
            Ok(secret) => Ok(Some(secret)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(unavailable(&error.to_string())),
        }
    }

    /// Only what is asked for by every attribute it has.
    fn search(&self, attributes: Attributes<'_>) -> Result<Vec<Item>> {
        let item = |secret| Item {
            label: String::new(),
            secret,
        };
        Ok(self.lookup(attributes)?.map(item).into_iter().collect())
    }

    fn clear(&self, attributes: Attributes<'_>) -> Result<()> {
        match fs::remove_file(self.at(attributes)) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                Err(unavailable(&error.to_string()))
            }
            _ => Ok(()),
        }
    }
}
