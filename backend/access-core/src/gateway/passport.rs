//! A gateway's passport, as far as it needs no `OpenPGP`: the statement its
//! owner signs, in plain text so they can read it, and who that owner is.
//! The form is written out in `losos-access`'s `gateway::passport`.

use alloc::string::String;

mod payout;
mod statement;

pub use payout::Payout;
pub use statement::Statement;

/// Why the passport does not hold.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PassportError {
    #[error("the passport statement is malformed: {0}")]
    Statement(String),
    #[error("the owner's key is unusable: {0}")]
    Key(String),
    #[error("the owner's signature does not verify")]
    Signature,
    #[error("the passport expired")]
    Expired,
}

/// The person behind a passport, as their key names them.
#[derive(
    Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, losos_fields::Fields,
)]
#[fields(get, new)]
pub struct Owner {
    /// Upper-case hex, no spaces.
    fingerprint: String,
    /// The primary user id, `Name <email>` as the owner wrote it.
    user_id: String,
}

#[cfg(test)]
mod tests;
