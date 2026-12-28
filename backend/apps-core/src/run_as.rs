//! The account an app runs as.

use alloc::{format, string::String};
use serde::{Deserialize, Serialize};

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

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            RunAs::Notshared => "notshared",
            RunAs::Shared => "shared",
            RunAs::Kindashared => "kindashared",
        }
    }

    /// The uid, which is also the gid.
    #[must_use]
    pub fn uid(self) -> u32 {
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
    #[must_use]
    pub fn container_uid(self) -> u32 {
        self.first_sub_id() + self.uid() - 1
    }

    /// Where this user's apps keep their files. Inside `/home/<user>/data`
    /// because that is the persisted directory (`modules/impermanence.nix`);
    /// anywhere else in the home is tmpfs and gone at the next boot.
    #[must_use]
    pub fn apps_root(self) -> String {
        format!("/home/{}/data/apps", self.as_str())
    }

    #[must_use]
    pub fn data_root(self, release: &str) -> String {
        format!("{}/{release}", self.apps_root())
    }
}
