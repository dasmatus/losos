//! The Docker accounts volumes belong to: what each calls its volumes, and
//! the ids its containers have on this box.

use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use anyhow::{ensure, Context as _};

use crate::record::Record;

/// The Docker account a volume is mounted for. On the disk files belong to
/// ids as a container sees them, 0 being its root, so they mean the same on
/// every box; the mount shows them as this box's ids for the account.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, user, group), build)]
pub struct Account {
    name: String,
    /// The daemon's user and group: a container's root.
    user: u32,
    group: u32,
    /// The first of its 65536 sub-ids: a container's id 1.
    first_sub_id: u32,
}

impl Account {
    /// The accounts in `listed`, lines such as `notshared:500000`: a name
    /// and the first of its daemon user's sub-ids. `users` is `/etc/passwd`.
    ///
    /// # Errors
    /// A line is no account, or its daemon has no user.
    pub fn all(listed: &str, users: &str) -> anyhow::Result<Vec<Self>> {
        let read = |entry| Self::read(entry, users);
        listed.split_whitespace().map(read).collect()
    }

    fn read(entry: &str, users: &str) -> anyhow::Result<Self> {
        let (name, sub) = entry.split_once(':').context("an account with no ids")?;
        let user = format!("docker-{name}");
        let mut lines = users
            .lines()
            .map(|line| line.split(':').collect::<Vec<_>>());
        let line = lines.find(|words| words.first() == Some(&user.as_str()));
        let line = line.with_context(|| format!("no user {user}"))?;
        Ok(Self {
            name: name.to_string(),
            user: line.get(2).context("no user id")?.parse()?,
            group: line.get(3).context("no group id")?.parse()?,
            first_sub_id: sub.parse()?,
        })
    }

    /// The name in the mesh of the volume this account calls `name`. Each
    /// account has names of its own, so none reaches another's volumes.
    ///
    /// # Errors
    /// `name` cannot name a volume.
    pub fn volume(&self, name: &str) -> anyhow::Result<String> {
        let fits = Record::valid_name(name) && name.len() <= 128;
        ensure!(fits, "{name:?} cannot name a volume");
        Ok(format!("{}.{name}", self.name))
    }

    /// What this account calls a volume of the mesh, if it is its own.
    #[must_use]
    pub fn own<'a>(&self, name: &'a str) -> Option<&'a str> {
        name.strip_prefix(self.name.as_str())?.strip_prefix('.')
    }

    /// Whether its volumes are for this box alone, and so sealed. Those of
    /// `mesh` move with their containers, and another box must read them.
    #[must_use]
    pub fn seals(&self) -> bool {
        self.name != "mesh"
    }

    /// The options `volume` is mounted with, ids mapped as the account's
    /// containers have them. One of the box's own keeps the box's ids.
    #[must_use]
    pub fn mount_options(&self, volume: &Record) -> String {
        let mut options = "nosuid,nodev,noatime,discard,errors=remount-ro".to_string();
        if volume.sealed() {
            // Zeros written ahead of use would be ciphertext in every copy.
            options.push_str(",noinit_itable");
        }
        if !self.is_box_own(volume) {
            let (user, group, sub) = (self.user, self.group, self.first_sub_id);
            let map = format!("u:0:{user}:1 g:0:{group}:1 b:1:{sub}:65536");
            options.push_str(",X-mount.idmap=");
            options.push_str(&map);
        }
        options
    }

    /// Whether `volume` holds the files of one of the box's apps, which the
    /// box and not Docker mounts.
    #[must_use]
    pub fn is_box_own(&self, volume: &Record) -> bool {
        let own = self.own(volume.name());
        own.is_some_and(|name| name.starts_with("box-"))
    }

    /// See that `volume` may be written to for this account. Its record is
    /// other boxes' word, and must not have this box send them readable data.
    ///
    /// # Errors
    /// It should be sealed and is not.
    pub fn trusts(&self, volume: &Record, formatted: bool) -> anyhow::Result<()> {
        let old = formatted && !self.is_box_own(volume);
        ensure!(
            volume.sealed() || !self.seals() || old,
            "it is not encrypted, and the volumes of {} have to be",
            self.name
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests;
