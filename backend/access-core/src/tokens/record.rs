//! One token, as the file keeps it and as the web UI sees it.

use alloc::string::String;

use serde::{Deserialize, Serialize};

/// What a token may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// GET only.
    Read,
    /// Everything a token may reach.
    Full,
}

impl Scope {
    #[must_use]
    pub fn allows(self, method: &str) -> bool {
        match self {
            Scope::Full => true,
            Scope::Read => method.eq_ignore_ascii_case("GET"),
        }
    }
}

/// One token as stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(id, fingerprint, expires, last_used, sha256),
    copy(scope),
    set(last_used),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct TokenRecord {
    id: String,
    name: String,
    fingerprint: String,
    scope: Scope,
    created: i64,
    expires: Option<i64>,
    last_used: Option<i64>,
    sha256: String,
    /// Who made it: the person signed in to the web UI when it was minted.
    /// A call with it runs as that person, with their groups. `None` for a
    /// token made with the spare key, which runs as the spare key does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    owner: Option<String>,
}

/// One token as the web UI sees it: everything but the hash.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(id, name, fingerprint, expires, last_used, owner))]
#[serde(rename_all = "camelCase")]
pub struct TokenView {
    id: String,
    name: String,
    fingerprint: String,
    scope: Scope,
    created: i64,
    expires: Option<i64>,
    last_used: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    owner: Option<String>,
}

impl From<&TokenRecord> for TokenView {
    fn from(record: &TokenRecord) -> TokenView {
        TokenView {
            id: record.id.clone(),
            name: record.name.clone(),
            fingerprint: record.fingerprint.clone(),
            scope: record.scope,
            created: record.created,
            expires: record.expires,
            last_used: record.last_used,
            owner: record.owner.clone(),
        }
    }
}
