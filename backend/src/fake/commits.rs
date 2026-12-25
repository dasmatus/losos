//! The commits the fake box was handed.

/// One commit in the fake's history.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct FakeCommit {
    sha: String,
    subject: String,
    body: String,
}

/// One app version in the fake's object store.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct FakeAppCommit {
    parent: Option<String>,
    files: std::collections::BTreeMap<String, String>,
    subject: String,
    body: String,
}
