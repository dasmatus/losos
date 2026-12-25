//! The names vouching goes by outside this crate, and the accounts and
//! groups an issuer has no say over.

/// One fixed name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
    /// The only header a proxy may forward an assertion in.
    Header,
    /// The variable with a JSON object of issuer name to base64 Ed25519
    /// public key, set by the admin who opts into vouching.
    KeysVariable,
    /// The administrators' group.
    Admins,
    /// The owner's account.
    Owner,
    /// The box's own account for the owner's apps.
    AppsAccount,
}

impl Word {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Header => "x-losos-vouched-assertion",
            Self::KeysVariable => "LOSOS_VOUCHED_KEYS",
            Self::Admins => "losos-admins",
            Self::Owner => "losos-owner",
            Self::AppsAccount => "notshared",
        }
    }
}
