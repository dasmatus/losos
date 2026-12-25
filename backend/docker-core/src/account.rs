//! The accounts that have a Docker daemon of their own.

use alloc::format;
use alloc::string::String;

/// An account of the box whose containers run in its own daemon. `Mesh`
/// is no person's account: its daemon holds only the mesh Swarm's tasks,
/// so whoever manages that Swarm reaches none of the others' data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Account {
    Notshared,
    Shared,
    Kindashared,
    Mesh,
}

impl Account {
    /// The account's name, as in `/home/<name>` and `docker-<name>`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Notshared => "notshared",
            Self::Shared => "shared",
            Self::Kindashared => "kindashared",
            Self::Mesh => "mesh",
        }
    }

    /// The account by its name, for a run-as value from a record; never
    /// the mesh's, which runs nothing of the box's own.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        [Self::Notshared, Self::Shared, Self::Kindashared]
            .into_iter()
            .find(|account| account.name() == name)
    }

    /// The homeless user that runs the account's daemon.
    #[must_use]
    pub fn daemon_user(self) -> String {
        format!("docker-{}", self.name())
    }

    /// The daemon's socket, in a 0700 folder of the daemon user's.
    #[must_use]
    pub fn socket(self) -> String {
        format!("/run/losos-docker/{}/docker.sock", self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::Account;

    #[test]
    fn accounts_have_their_own_user_and_socket() {
        assert_eq!(Account::named("shared"), Some(Account::Shared));
        assert_eq!(Account::named("docker-shared"), None);
        assert_eq!(Account::Kindashared.daemon_user(), "docker-kindashared");
        assert_eq!(
            Account::Notshared.socket(),
            "/run/losos-docker/notshared/docker.sock"
        );
    }
}
