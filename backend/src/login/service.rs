//! Whether the box signs people in itself: `LOSOS_IDENTITY=losos-login`
//! (`modules/identity.nix`), with `losos-login` keeping their second factors.

/// The box's own sign-in service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignIn {
    /// `losos-login`: factors are added on the account pane, behind the
    /// password.
    LososLogin,
}

impl SignIn {
    /// The service `LOSOS_IDENTITY` names, if the box signs people in
    /// itself at all.
    #[must_use]
    pub fn from_env() -> Option<SignIn> {
        match std::env::var("LOSOS_IDENTITY").ok()?.as_str() {
            "losos-login" => Some(Self::LososLogin),
            _ => None,
        }
    }
}
