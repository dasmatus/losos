//! The service a repair is about.

use alloc::string::String;

use serde_json::Value;

use super::Kind;

/// A broken service as the box finds it.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get(id, name, reason, compose, mark), copy(kind), build)]
pub struct Service {
    kind: Kind,
    id: String,
    name: String,
    /// What the box says of the failure.
    reason: String,
    /// Its settings, as a Compose file.
    compose: Value,
    /// Its settings, hashed. They changed when this did.
    mark: String,
}
