//! What a call, a person and a connection are named.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use core::fmt;

use crate::refusal::Refusal;

/// A Matrix user id, `@localpart:server`, checked for shape only.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UserId(String);

impl UserId {
    /// # Errors
    /// When `id` is not shaped like one.
    pub fn parse(id: &str) -> Result<Self, Refusal> {
        let rest = id.strip_prefix('@').ok_or(Refusal::BadUser)?;
        let (local, server) = rest.split_once(':').ok_or(Refusal::BadUser)?;
        let local_ok = !local.is_empty()
            && local.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._=-/+".contains(&byte)
            });
        let server_ok = !server.is_empty()
            && server
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-:[]".contains(&byte));
        if !local_ok || !server_ok || id.len() > 255 {
            return Err(Refusal::BadUser);
        }
        Ok(UserId(id.to_owned()))
    }

    /// The homeserver the person is on.
    #[must_use]
    pub fn server(&self) -> &str {
        self.0.split_once(':').map_or_default(|(_, server)| server)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The made-up id of the guest who came in as `pid`, on a server no
    /// homeserver answers for.
    pub(crate) fn guest(pid: ParticipantId) -> Self {
        UserId(format!("@guest-{pid}:guest.invalid"))
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// 128 random bits as hex. Knowing it is not enough to join: the person
/// must also be listed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, losos_fields::Fields)]
#[fields(names(value), get, new)]
pub struct CallId(String);

impl CallId {
    /// 128 random bits as a call or an invite carries them.
    #[must_use]
    pub fn hex(bits: [u8; 16]) -> String {
        format!("{:032x}", u128::from_be_bytes(bits))
    }

    /// # Errors
    /// When `id` is not shaped like one.
    pub fn parse(id: &str) -> Result<Self, Refusal> {
        if id.len() == 32
            && id
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            Ok(CallId(id.to_owned()))
        } else {
            Err(Refusal::NoSuchCall)
        }
    }
}

/// One connection to the SFU, numbered by the loop.
pub type ParticipantId = u64;

#[cfg(test)]
mod tests;
