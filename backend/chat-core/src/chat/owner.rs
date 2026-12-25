//! Whose a Matrix token is, and the owners lososd remembers. Times are read
//! off one clock that only goes forward, as the time since its start.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use core::time::Duration;

use super::{ChatError, Homeserver, UserId};

/// Whose a token is: the user and the device it signs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner {
    pub user_id: String,
    pub device_id: String,
}

impl Owner {
    /// Ask the homeserver whose `token` is. `None`: it does not know it.
    ///
    /// # Errors
    /// When the homeserver cannot be asked.
    pub fn ask(homeserver: &dyn Homeserver, token: &str) -> Result<Option<Owner>, ChatError> {
        let path = "/_matrix/client/v3/account/whoami";
        let answer = homeserver.call("GET", path, token, None)?;
        let user_id = answer.granted("user_id").ok();
        Ok(user_id.map(|user_id| Owner {
            user_id,
            device_id: answer.text("device_id").unwrap_or_default().to_string(),
        }))
    }

    /// The sign-in name, when the user is one of `server_name`'s.
    #[must_use]
    pub fn name_on(&self, server_name: &str) -> Option<&str> {
        UserId::name_on(&self.user_id, server_name)
    }
}

/// The limits on remembered owners. A token never changes owner, so they
/// only bound the table.
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
enum OwnerLimit {
    /// Seconds an owner is remembered.
    Seconds = 300,
    /// Tokens remembered at once.
    Tokens = 1024,
}

/// The owners remembered, by the hash of their token.
#[derive(Debug, Default)]
pub struct Owners(BTreeMap<[u8; 32], (Owner, Duration)>);

impl Owners {
    /// The owner remembered for the token hashed to `key`.
    #[must_use]
    pub fn recall(&self, key: &[u8; 32], now: Duration) -> Option<Owner> {
        let (owner, at) = self.0.get(key)?;
        Self::is_fresh(*at, now).then(|| owner.clone())
    }

    /// Remember an owner. A full table drops the old ones, or everything
    /// when none is old.
    pub fn remember(&mut self, key: [u8; 32], owner: Owner, now: Duration) {
        let most = usize::from(OwnerLimit::Tokens as u16);
        if self.0.len() >= most {
            self.0.retain(|_, (_, at)| Self::is_fresh(*at, now));
            if self.0.len() >= most {
                self.0.clear();
            }
        }
        self.0.insert(key, (owner, now));
    }

    /// Forget every owner.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    fn is_fresh(at: Duration, now: Duration) -> bool {
        now.saturating_sub(at) < Duration::from_secs(u64::from(OwnerLimit::Seconds as u16))
    }
}

#[cfg(test)]
mod tests {
    use super::super::scripted::Scripted;
    use super::{Duration, Owner, Owners};
    use serde_json::json;

    fn eva() -> Owner {
        Owner {
            user_id: "@eva:mattbox.local".into(),
            device_id: "DEV1".into(),
        }
    }

    #[test]
    fn an_owner_is_remembered_for_five_minutes() {
        let mut owners = Owners::default();
        owners.remember([1; 32], eva(), Duration::from_secs(10));
        let recall = |secs| owners.recall(&[1; 32], Duration::from_secs(secs));
        assert_eq!(recall(309), Some(eva()));
        assert_eq!(recall(310), None);
        assert_eq!(owners.recall(&[2; 32], Duration::from_secs(10)), None);
    }

    #[test]
    fn a_full_table_keeps_what_is_fresh() {
        let mut owners = Owners::default();
        let key = |slot: u16| {
            let mut key = [0; 32];
            key[..2].copy_from_slice(&slot.to_be_bytes());
            key
        };
        owners.remember(key(0), eva(), Duration::ZERO);
        let later = Duration::from_secs(300);
        for slot in 1..=1024 {
            owners.remember(key(slot), eva(), later);
        }
        assert_eq!(owners.0.len(), 1024);
        owners.remember(key(2000), eva(), later);
        assert_eq!(owners.0.len(), 1);
    }

    #[test]
    fn the_homeserver_says_whose_a_token_is() {
        let hs = Scripted::always(json!({ "user_id": "@eva:mattbox.local", "device_id": "DEV1" }));
        let owner = Owner::ask(&hs, "as-token").unwrap().unwrap();
        assert_eq!(owner, eva());
        assert_eq!(owner.name_on("mattbox.local"), Some("eva"));
        assert_eq!(owner.name_on("other.local"), None);
        let unknown = Scripted::refusing(401, "M_UNKNOWN_TOKEN");
        assert_eq!(Owner::ask(&unknown, "as-token").unwrap(), None);
    }
}
