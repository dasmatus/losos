//! The words themselves, each written once.

/// Makes [`State`] and both ways between it and its words from one table.
macro_rules! states {
    ($($(#[$about:meta])* $name:ident = $word:literal,)+) => {
        /// Where a job, a status, a share, a sync or a node stands.
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
        pub enum State {
            /// A word that is not on this list, from a newer LosOS or from
            /// Docker. Also Docker's own word for a node it lost sight of.
            #[default]
            Unknown,
            $($(#[$about])* $name,)+
        }

        impl State {
            /// The word in the JSON and the databases.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    Self::Unknown => "unknown",
                    $(Self::$name => $word,)+
                }
            }

            /// The state a word stands for, [`State::Unknown`] if none. For
            /// what LosOS or Docker wrote, which must stay readable.
            #[must_use]
            pub fn read(word: &str) -> Self {
                match word {
                    $($word => Self::$name,)+
                    _ => Self::Unknown,
                }
            }

            /// All of them, for the tests.
            #[cfg(test)]
            pub(crate) fn every() -> impl Iterator<Item = Self> {
                [Self::Unknown, $(Self::$name,)+].into_iter()
            }
        }
    };
}

states! {
    // Jobs, runs and checks.
    Queued = "queued",
    Pending = "pending",
    Running = "running",
    Paused = "paused",
    Success = "success",
    Failure = "failure",
    /// It could not run at all, which is not the same as failing.
    Error = "error",
    Warning = "warning",
    Cancelled = "cancelled",
    Skipped = "skipped",
    Stopped = "stopped",
    Done = "done",
    Failed = "failed",
    /// A job the edge does not know, or no longer.
    Lost = "lost",

    // The box's own rebuild.
    Idle = "idle",
    Building = "building",

    // Shares between boxes.
    Accepted = "accepted",
    Declined = "declined",

    // Syncs with a repository.
    Ok = "ok",
    Off = "off",
    Synced = "synced",
    /// Kept on the box alone, until LosOS Repos is there.
    Local = "local",
    Waiting = "waiting",
    /// Both sides moved.
    Diverged = "diverged",
    Refused = "refused",
    /// Files on the box were changed by hand, so it keeps its own.
    Kept = "kept",
    /// What it follows is older than what the box runs.
    Holding = "holding",
    Unavailable = "unavailable",

    // Issues and pull requests.
    Open = "open",
    Closed = "closed",

    // A box in its Swarm, and the Swarm's nodes.
    Alone = "alone",
    Inactive = "inactive",
    Active = "active",
    /// It waits for its Swarm's unlock key.
    Locked = "locked",
    Worker = "worker",
    Manager = "manager",
    Ready = "ready",
    Down = "down",
    Disconnected = "disconnected",

    // A Swarm task, beside pending, running, accepted, ready and failed.
    New = "new",
    Allocated = "allocated",
    Assigned = "assigned",
    Preparing = "preparing",
    Starting = "starting",
    Complete = "complete",
    Shutdown = "shutdown",
    Rejected = "rejected",
    Remove = "remove",
    Orphaned = "orphaned",

    // A domain that reaches its box.
    Live = "live",

    // A coin payment, beside waiting.
    Seen = "seen",
    Underpaid = "underpaid",
    Confirming = "confirming",
    Paid = "paid",
    Late = "late",
    Repricing = "repricing",

    // A report on its way to GitHub, beside starting, failed and cancelled.
    SignIn = "sign-in",
    Sent = "sent",
    Cancelling = "cancelling",

    /// An app or a service on its way off the box.
    Removing = "removing",
}
