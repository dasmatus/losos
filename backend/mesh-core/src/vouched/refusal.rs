//! Why a vouched assertion was refused, and the words an admin is shown.

/// Why an assertion was not accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Format,
    Signature,
    Expired,
    Issuer,
    Stale,
    Owner,
    Reserved,
    Group,
    LastAdmin,
}

impl Refusal {
    /// The words returned to an admin who posted an unusable assertion.
    #[must_use]
    pub fn detail(self) -> &'static str {
        match self {
            Self::Format => "the assertion is not in the vouched format",
            Self::Signature => "the issuer's key does not sign this assertion",
            Self::Expired => "the assertion has expired",
            Self::Issuer => "the subject is not on the issuing server",
            Self::Stale => "a newer assertion has already been applied",
            Self::Owner => "the owner's account is not federated",
            Self::Reserved => "that name belongs to one of the box's own accounts",
            Self::Group => "an issuer cannot grant the administrators group",
            Self::LastAdmin => "the last administrator cannot be removed by an assertion",
        }
    }
}
