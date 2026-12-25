//! What the box remembers about its seed, `seed.json`.

use super::Upstream;
use alloc::string::{String, ToString};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Record {
    pub url: String,
    pub name: String,
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub cloned: bool,
    #[serde(default)]
    pub assigned: bool,
    #[serde(default)]
    pub error: Option<String>,
}

impl Record {
    #[must_use]
    pub fn fresh(url: &str) -> Record {
        Record {
            url: url.to_string(),
            name: Upstream::repo_name().to_string(),
            owner: None,
            cloned: false,
            assigned: false,
            error: None,
        }
    }

    /// Point the record at `url`, under the name the seed has now.
    pub fn aim(&mut self, url: &str) {
        self.url = url.to_string();
        self.name = Upstream::repo_name().to_string();
    }

    /// The owner it was given to, when it was.
    #[must_use]
    pub fn given_to(&self) -> Option<&str> {
        self.owner.as_deref().filter(|_| self.assigned)
    }

    /// The clone is on disk.
    pub fn landed(&mut self) {
        self.cloned = true;
        self.error = None;
    }

    /// The clone waits for the first person.
    pub fn wait(&mut self) {
        self.assigned = false;
        self.owner = None;
        self.error = None;
    }

    /// The clone is `login`'s.
    pub fn give(&mut self, login: &str) {
        self.owner = Some(login.to_string());
        self.assigned = true;
        self.landed();
    }

    /// `failed`, `ready`, `waiting` (cloned, no owner yet) or `missing`.
    #[must_use]
    pub fn sync(&self) -> &'static str {
        if self.error.is_some() {
            "failed"
        } else if self.assigned {
            "ready"
        } else if self.cloned {
            "waiting"
        } else {
            "missing"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Record;

    #[test]
    fn a_seed_is_cloned_then_waits_then_is_given() {
        let mut record = Record::fresh("/up");
        assert_eq!((record.sync(), &*record.name), ("missing", "losos"));
        record.landed();
        record.wait();
        assert_eq!((record.sync(), record.given_to()), ("waiting", None));
        record.give("eva");
        assert_eq!((record.sync(), record.given_to()), ("ready", Some("eva")));
        record.error = Some("no network".into());
        assert_eq!(record.sync(), "failed");
    }

    #[test]
    fn an_older_record_still_opens() {
        let record: Record = serde_json::from_str(r#"{"url":"/up","name":"losos"}"#).unwrap();
        assert_eq!(record, Record::fresh("/up"));
    }
}
