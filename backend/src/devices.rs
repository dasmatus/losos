//! `POST /api/devices/cloud` and `POST /api/devices/repos`: credentials for
//! one computer of the owner's. The rules are `losos-people-core`'s.
//!
//! The terminal client asks the box for a credential of that computer's own,
//! keeps it in the computer's keychain and points the file manager and git
//! at it. The owner's password never leaves the call, and what is stored on
//! the computer can be revoked on its own.
//!
//! Both routes check the owner's password against LosOS Login's people file
//! first. LosOS Cloud then makes the app password for the owner on its
//! socket (`crate::pins::CloudRequest::MintKey`). LosOS Repos holds no
//! passwords: lososd asks it, as its administrator, for a token
//! (`crate::config_repo::GitOp::CreateToken`).

pub use losos_people_core::account_errors::GitOff;
pub use losos_people_core::computer_name::ComputerName;
pub use losos_people_core::minted::Minted;

/// [`ComputerName::repos_scopes`].
pub const GIT_SCOPES: [&str; 2] = ComputerName::repos_scopes();

/// [`ComputerName::repos_path`].
pub const REPOS_PATH: &str = ComputerName::repos_path();

/// [`ComputerName::dav_path`].
pub(crate) fn dav_path(user: &str) -> String {
    ComputerName::dav_path(user)
}

/// [`ComputerName::check`].
pub(crate) fn validate_device(name: &str) -> Result<String, String> {
    ComputerName::check(name)
}

/// [`ComputerName::credential`].
pub(crate) fn credential_name(device: &str) -> String {
    ComputerName::credential(device)
}

/// [`Minted::app_password`].
pub(crate) fn interpret_app_password(status: u16, body: &str) -> Minted {
    Minted::app_password(status, body)
}

/// [`Minted::token`].
pub(crate) fn interpret_token(status: u16, body: &str) -> Minted {
    Minted::token(status, body)
}
