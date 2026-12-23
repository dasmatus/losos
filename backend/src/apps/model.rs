//! What lososd keeps for each app: its name, the account it runs as, its
//! kind, its phase and the errors a request can end in.

/// Longest app name, a DNS label. The pins plugin takes the same names, so
/// the rule lives in `losos-names`.
pub use losos_names::MAX_RELEASE_CHARS;
use serde::{Deserialize, Serialize};

/// The lowest port an unprivileged process can bind. Every app runs without
/// root and without capabilities, so an app that listens below this cannot
/// start, and it is better told so than left crash-looping.
pub const FIRST_UNPRIVILEGED_PORT: u16 = 1024;

/// A request the owner can act on, in a sentence. The HTTP layer answers it
/// as a 400.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);

pub(crate) fn invalid<T>(message: impl Into<String>) -> anyhow::Result<T> {
    Err(anyhow::Error::new(Invalid(message.into())))
}

/// An install that cannot happen on this box right now: no cluster to run it
/// in, the shared side locked, a job already running. The HTTP layer answers
/// it as a 409.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Conflict(pub String);

pub(crate) fn conflict<T>(message: impl Into<String>) -> anyhow::Result<T> {
    Err(anyhow::Error::new(Conflict(message.into())))
}

// ── Who the app runs as ───────────────────────────────────────────────────

/// The three data users of `modules/configuration.nix`. Their uids are pinned
/// there and asserted by `nix/tests/impermanence.nix`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunAs {
    /// uid 1000, the private side. Always available.
    Notshared,
    /// uid 1001, the side lent to the mesh. Its data domain is fscrypt-locked
    /// while the box does not share its disk (`modules/fscrypt.nix`), so an
    /// app can run as it only then.
    Shared,
    /// uid 1004, the side lent to the local edge gateways of this box's own
    /// network and nothing further. Its domain is locked while the box does
    /// not share with them (`losos.sharingLocally`).
    Kindashared,
}

impl RunAs {
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "notshared" => Some(RunAs::Notshared),
            "shared" => Some(RunAs::Shared),
            "kindashared" => Some(RunAs::Kindashared),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            RunAs::Notshared => "notshared",
            RunAs::Shared => "shared",
            RunAs::Kindashared => "kindashared",
        }
    }

    /// The uid, which is also the gid.
    pub(crate) fn uid(self) -> u32 {
        match self {
            RunAs::Notshared => 1000,
            RunAs::Shared => 1001,
            RunAs::Kindashared => 1004,
        }
    }

    /// The first id of `docker-<account>`'s range (`modules/docker.nix`).
    fn first_sub_id(self) -> u32 {
        match self {
            RunAs::Notshared => 500_000,
            RunAs::Shared => 600_000,
            RunAs::Kindashared => 700_000,
        }
    }

    /// The box's id for [`Self::uid`] inside a container: rootless Docker
    /// maps root to its own user and every id from 1 up into its range.
    pub(crate) fn container_uid(self) -> u32 {
        self.first_sub_id() + self.uid() - 1
    }

    /// Where this user's apps keep their files. Inside `/home/<user>/data`
    /// because that is the persisted directory (`modules/impermanence.nix`);
    /// anywhere else in the home is tmpfs and gone at the next boot.
    pub(crate) fn apps_root(self) -> String {
        format!("/home/{}/data/apps", self.as_str())
    }

    pub(crate) fn data_root(self, release: &str) -> String {
        format!("{}/{release}", self.apps_root())
    }
}

/// Where an installed app came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppKind {
    /// A Helm chart from before apps were Compose only. Such an app can
    /// only be removed: the job deletes its namespace in the cluster.
    #[default]
    Chart,
    /// A Compose file in the LosOS app format (`crate::compose`): made by
    /// the AI builder, pasted by the owner, or one of the box's own.
    Compose,
}

// ── The app's name ────────────────────────────────────────────────────────

/// A release name: a DNS label, short enough for the namespace prefix.
pub(crate) fn validate_release(name: &str) -> anyhow::Result<()> {
    if losos_names::release(name) {
        Ok(())
    } else {
        invalid(format!(
            "Name the app with small letters, digits and dashes, starting with a letter, \
             at most {MAX_RELEASE_CHARS} characters."
        ))
    }
}

// ── The record of an installed app ────────────────────────────────────────

/// Where an app is in its life. The job writes `running` or `failed` when it
/// ends; lososd writes the other two when it starts one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Installing,
    Running,
    Failed,
    Removing,
}

impl Phase {
    /// A job is meant to be running in this phase.
    pub(crate) fn busy(self) -> bool {
        matches!(self, Phase::Installing | Phase::Removing)
    }
}

/// One installed app, as `<apps dir>/<release>/app.json`. The install job
/// reads it and writes the outcome back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub release: String,
    #[serde(default)]
    pub kind: AppKind,
    /// The name the page shows for a [`AppKind::Compose`] app.
    #[serde(default)]
    pub title: Option<String>,
    pub run_as: RunAs,
    /// The port Traefik forwards to the app, from `losos.apps.ports`.
    pub front_port: u16,
    /// The port the app listens on, once the job has shaped its file.
    #[serde(default)]
    pub app_port: Option<u16>,
    pub phase: Phase,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub updated_at: u64,
}
