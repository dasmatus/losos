//! What the page is told instead of a repair.

/// Why a repair was not started.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum NotStarted {
    #[error("Repairs with OpenCode are off. Turn them on in Settings, under AI.")]
    Off,
    #[error("The box is repairing a service already.")]
    Busy,
    #[error("This service is still starting. Wait for it to finish, then try again.")]
    Starting,
    #[error("There is no such service, or its settings are a file only a person changes.")]
    Unknown,
    /// Until this unix time.
    #[error("The limit for repairs is reached.")]
    Paused(&'static str, u64),
}
