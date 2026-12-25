//! The import's report: how many factors were found, carried and already
//! there, and each one left behind with the reason. Names and labels only,
//! never a secret or a key.

use serde::Serialize;

/// Counts for one kind of factor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, edit)]
pub struct Counts {
    /// In Authelia's database.
    found: u64,
    /// Written to LosOS Login by this run.
    carried: u64,
    /// Already in LosOS Login, left as it was.
    present: u64,
}

/// Which kind of factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    App,
    Passkey,
}

/// Why a factor was not carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// Not SHA1, six digits and 30 seconds, the only app LosOS Login takes.
    NotDefaultApp,
    /// The key did not open the value.
    Unreadable,
    /// The opened secret is not base32 text.
    NotBase32,
    /// Made for no name, or for one passkeys cannot be used on.
    NoName,
    /// An old U2F security key, bound to an address instead of a name.
    LegacyU2f,
    /// A public key of a kind LosOS Login cannot check.
    KeyKind,
    /// The credential id is not base64.
    BadId,
    /// LosOS Login keeps this credential id for someone else.
    IdTaken,
}

/// One factor left behind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(reason, detail), copy(kind))]
pub struct Skipped {
    kind: Kind,
    person: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    reason: Reason,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

/// The whole report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(schema, skipped),
    copy(apps, passkeys),
    edit(apps, passkeys),
    with(schema)
)]
pub struct Report {
    /// Authelia's schema version.
    schema: i64,
    apps: Counts,
    passkeys: Counts,
    skipped: Vec<Skipped>,
}

impl Report {
    /// Note a factor left behind.
    pub fn skip(&mut self, kind: Kind, person: &str, label: Option<&str>, reason: Reason) {
        self.skip_with(kind, person, label, (reason, None));
    }

    /// Note a factor left behind, with a word on what it was.
    pub fn skip_with(
        &mut self,
        kind: Kind,
        person: &str,
        label: Option<&str>,
        (reason, detail): (Reason, Option<String>),
    ) {
        self.skipped.push(Skipped {
            kind,
            person: person.to_owned(),
            label: label.map(str::to_owned),
            reason,
            detail,
        });
    }
}
