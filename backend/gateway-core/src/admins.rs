//! The gateway's admins, as `admins.json` keeps them beside the manage key.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_people_core::account_name::AccountName;
use losos_people_core::password::Secret;
use losos_people_core::password_hash::PasswordHash;
use losos_people_core::random::Random;
use losos_sign_in_core::factor::totp::Totp;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::refusal::Refusal;
use home::Home;

mod home;

/// An authenticator app, and the step of the last code taken from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Factor {
    secret: Vec<u8>,
    used: u64,
}

/// One admin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Admin {
    /// Argon2id, in PHC form.
    hash: String,
    /// None until their first sign-in, which sets it up.
    #[serde(default)]
    factor: Option<Factor>,
    added_at: u64,
    added_by: String,
    /// The box whose passkey signs them in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    home: Option<Home>,
}

/// Every admin, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Admins {
    #[serde(default)]
    admins: BTreeMap<String, Admin>,
}

impl Admins {
    /// The hash of a password an admin chose, made outside any lock: it
    /// takes 64 MiB and part of a second.
    ///
    /// # Errors
    /// The password is too weak.
    pub fn hash(password: &str, random: &impl Random) -> Result<String, Refusal> {
        let secret = Secret::chosen(password).map_err(Refusal::Rule)?;
        PasswordHash::make(&secret, random).map_err(|_| Refusal::NoRandom)
    }

    /// Whether `password` belongs to `hash`. Without a hash it takes as long
    /// and says no, so the time does not tell which names there are.
    #[must_use]
    pub fn matches(hash: Option<&str>, password: &str) -> bool {
        let decoy = "$argon2id$v=19$m=65536,t=3,p=4$AAAAAAAAAAAAAAAAAAAAAA$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
        let Ok(secret) = Secret::tried(password) else {
            return false;
        };
        PasswordHash::matches(hash.unwrap_or(decoy), &secret) && hash.is_some()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.admins.is_empty()
    }

    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.admins.contains_key(name)
    }

    /// The hash kept for `name`.
    #[must_use]
    pub fn hash_of(&self, name: &str) -> Option<&str> {
        self.admins.get(name).map(|admin| admin.hash.as_str())
    }

    /// Whether `name` has an authenticator app set up.
    #[must_use]
    pub fn has_factor(&self, name: &str) -> bool {
        self.admins
            .get(name)
            .is_some_and(|admin| admin.factor.is_some())
    }

    /// Add an admin with the password whose `hash` this is.
    ///
    /// # Errors
    /// The name is taken, or is not one.
    pub fn add(&mut self, name: &str, hash: String, by: &str, now: u64) -> Result<(), Refusal> {
        let name = AccountName::check(name).map_err(Refusal::Rule)?;
        if self.has(name) {
            return Err(Refusal::Rule(format!("{name} is an admin already")));
        }
        let admin = Admin {
            hash,
            factor: None,
            added_at: now,
            added_by: by.to_string(),
            home: None,
        };
        self.admins.insert(name.to_string(), admin);
        Ok(())
    }

    /// Take an admin off. The last one can go too: the manage key still
    /// opens the gateway.
    ///
    /// # Errors
    /// There is no such admin.
    pub fn remove(&mut self, name: &str) -> Result<(), Refusal> {
        let gone = self.admins.remove(name);
        gone.map(drop).ok_or_else(|| Self::unknown(name))
    }

    /// A new password. With `forget_app` they set up an authenticator app
    /// again at the next sign-in (a lost phone), and their box is unlinked.
    ///
    /// # Errors
    /// There is no such admin.
    pub fn renew(&mut self, name: &str, hash: String, forget_app: bool) -> Result<(), Refusal> {
        let admin = self
            .admins
            .get_mut(name)
            .ok_or_else(|| Self::unknown(name))?;
        admin.hash = hash;
        if forget_app {
            admin.factor = None;
            admin.home = None;
        }
        Ok(())
    }

    /// Take `code` from the app set up for `name`. A code works once.
    pub(crate) fn take_code(&mut self, name: &str, code: &str, now: u64) -> Result<(), Refusal> {
        let kept = self.admins.get_mut(name);
        let factor = kept
            .and_then(|admin| admin.factor.as_mut())
            .ok_or(Refusal::Wrong)?;
        let app = Totp::from_bytes(factor.secret.clone());
        factor.used = app
            .check(code, now, Some(factor.used))
            .ok_or(Refusal::Wrong)?;
        Ok(())
    }

    /// Set `app` up for `name`, once `code` proves that their phone has it.
    pub(crate) fn set_up(
        &mut self,
        name: &str,
        app: &Totp,
        code: &str,
        now: u64,
    ) -> Result<(), Refusal> {
        let admin = self.admins.get_mut(name).ok_or(Refusal::Wrong)?;
        // Two sign-ins at once: the first one to finish decides.
        if admin.factor.is_some() {
            return Err(Refusal::Late);
        }
        let used = app.check(code, now, None).ok_or(Refusal::Wrong)?;
        admin.factor = Some(Factor {
            secret: app.bytes().to_vec(),
            used,
        });
        Ok(())
    }

    /// The admins as the page lists them, with no secret.
    #[must_use]
    pub fn rows(&self) -> Vec<Value> {
        let row = |(name, admin): (&String, &Admin)| {
            json!({
                "name": name,
                "secondFactor": admin.factor.is_some(),
                "addedAt": admin.added_at,
                "addedBy": admin.added_by,
                "box": admin.home.as_ref().map(Home::id),
            })
        };
        self.admins.iter().map(row).collect()
    }

    fn unknown(name: &str) -> Refusal {
        Refusal::Unknown(name.to_string())
    }
}

#[cfg(test)]
mod tests;
