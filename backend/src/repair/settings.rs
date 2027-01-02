//! Whether repairs are on, as `modules/repair.nix` says.

/// Repairs that are on.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(copy(automatic))]
pub(super) struct Settings {
    /// The box starts repairs by itself.
    automatic: bool,
}

impl Settings {
    /// `None` unless both switches are on: the one for AI, and the one for
    /// repairs. A box that says nothing has them off.
    pub(super) fn from_env() -> Option<Self> {
        Self::read(|name| std::env::var(name).ok())
    }

    pub(super) fn read(lookup: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let is = |name: &str, value: &str| lookup(name).as_deref() == Some(value);
        let on = is("LOSOS_AI_DISABLE", "0") && is("LOSOS_AI_REPAIR", "1");
        on.then(|| Self {
            automatic: is("LOSOS_REPAIR_AUTOMATIC", "1"),
        })
    }
}
