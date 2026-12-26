//! A device code that waits for a person's answer.

use alloc::string::String;

/// A code waiting for a person, as the approval page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub client_name: String,
    pub user_code: String,
    pub scope: String,
}
