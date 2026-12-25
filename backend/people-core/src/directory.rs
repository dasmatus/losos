//! The computers joined to the box, as `directory.json` holds them.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::computer_name::ComputerName;
use crate::directory_token::DirectoryToken;
use crate::hex::Hex;
use crate::person::Listed;
use crate::random::Random;

/// One joined computer as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    id: String,
    /// The computer's name ([`ComputerName::check`]).
    device: String,
    /// The administrator who joined it, `None` for the spare key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    joined_by: Option<String>,
    created: i64,
    #[serde(default)]
    last_used: Option<i64>,
    sha256: String,
}

impl Record {
    /// Whether `hash` is this computer's, looking at every byte.
    fn has_hash(&self, hash: &str) -> bool {
        self.sha256.len() == hash.len()
            && self
                .sha256
                .bytes()
                .zip(hash.bytes())
                .fold(0u8, |seen, (kept, given)| seen | (kept ^ given))
                == 0
    }

    /// Note a use at `now`, and say whether to save it: at most every five
    /// minutes, so a fleet's timers do not rewrite the file on every read.
    fn touch(&mut self, now: i64) -> bool {
        let due = self.last_used.is_none_or(|last| now - last >= 300);
        if due {
            self.last_used = Some(now);
        }
        due
    }
}

/// One joined computer as the admin pages see it: everything but the hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(id, device, joined_by, last_used), take(id, device))]
#[serde(rename_all = "camelCase")]
pub struct Computer {
    id: String,
    device: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    joined_by: Option<String>,
    created: i64,
    last_used: Option<i64>,
}

impl From<&Record> for Computer {
    fn from(record: &Record) -> Computer {
        Computer {
            id: record.id.clone(),
            device: record.device.clone(),
            joined_by: record.joined_by.clone(),
            created: record.created,
            last_used: record.last_used,
        }
    }
}

/// What went wrong, as the HTTP layer answers it.
#[derive(Debug, thiserror::Error)]
pub enum DirectoryError {
    /// 400: the sentence is shown.
    #[error("{0}")]
    Invalid(String),
    /// 409.
    #[error("{} computers are already joined; take one out first", Joined::most())]
    Full,
    /// 404.
    #[error("no joined computer has that id")]
    NotFound,
    #[error(transparent)]
    Io(#[from] anyhow::Error),
}

/// Every joined computer, oldest first.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Joined {
    records: Vec<Record>,
}

impl Joined {
    /// Most computers one box keeps a token for.
    #[must_use]
    pub const fn most() -> usize {
        256
    }

    /// The computers, without their hashes.
    #[must_use]
    pub fn list(&self) -> Vec<Computer> {
        self.records.iter().map(Computer::from).collect()
    }

    /// Join `device`: a new token for it, answered once.
    ///
    /// # Errors
    /// When the name is refused, the box is full or there are no random
    /// bytes.
    pub fn join(
        &mut self,
        device: &str,
        joined_by: Option<&str>,
        now: i64,
        random: &impl Random,
    ) -> Result<(String, Computer), DirectoryError> {
        let device = ComputerName::check(device).map_err(DirectoryError::Invalid)?;
        // Joining again under the same name replaces the old token, so a
        // reinstalled laptop does not leave one behind.
        self.records.retain(|record| record.device != device);
        if self.records.len() >= Self::most() {
            return Err(DirectoryError::Full);
        }
        let id = loop {
            let id = DirectoryToken::fresh_id(random).map_err(anyhow::Error::from)?;
            if !self.records.iter().any(|record| record.id == id) {
                break id;
            }
        };
        let token = DirectoryToken::fresh(&id, random).map_err(anyhow::Error::from)?;
        let record = Record {
            id,
            device,
            joined_by: joined_by.map(ToString::to_string),
            created: now,
            last_used: None,
            sha256: Hex::sha256(&token),
        };
        let computer = Computer::from(&record);
        self.records.push(record);
        Ok((token, computer))
    }

    /// Take a computer out: its token stops working at once.
    ///
    /// # Errors
    /// When no computer has that id.
    pub fn remove(&mut self, id: &str) -> Result<(), DirectoryError> {
        let before = self.records.len();
        self.records.retain(|record| record.id != id);
        if self.records.len() == before {
            return Err(DirectoryError::NotFound);
        }
        Ok(())
    }

    /// The computer `token` belongs to, as it was before this use, and
    /// whether the list is to be saved. Every failure is the same `None`.
    pub fn check(&mut self, token: &str, now: i64) -> Option<(Computer, bool)> {
        let id = DirectoryToken::id(token)?;
        let hash = Hex::sha256(token);
        let record = self.records.iter_mut().find(|record| record.id == id)?;
        if !record.has_hash(&hash) {
            return None;
        }
        let computer = Computer::from(&*record);
        Some((computer, record.touch(now)))
    }

    /// The people list a joined computer reads: what it needs to lock an
    /// account and keep a name in step, and nothing it could sign in with.
    #[must_use]
    pub fn people(listed: &[Listed]) -> Value {
        json!({ "people": listed })
    }
}
