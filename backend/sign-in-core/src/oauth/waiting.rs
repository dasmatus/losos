//! A device code that waits for a person's answer.

use alloc::string::String;

/// A code waiting for a person, as the approval page shows it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Waiting {
    client_name: String,
    user_code: String,
    scope: String,
}
