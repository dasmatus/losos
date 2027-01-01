//! The local edge gateway this box joined, and the ones it left.

use super::{atomic_write, read_state, remove_if_present, IoLosos};
use crate::edge::{EdgeStatus, Left, Manager, Tier};
use std::path::PathBuf;

impl IoLosos {
    /// Whether the gateway in use may manage this box now
    /// ([`Manager::active`]): the box joined this very gateway, and it is
    /// still the path.
    pub(crate) fn edge_manager_active(&self) -> bool {
        let managed_by = read_state(&self.paths.state_file()).into_managed_by();
        managed_by.is_some() && Manager::active(managed_by.as_deref(), &self.edge_cached())
    }

    /// The address of the gateway this box joined.
    pub(crate) fn managed_by(&self) -> Option<String> {
        read_state(&self.paths.state_file()).into_managed_by()
    }

    /// The gateway this box joined, by address and by the name it gave when it
    /// last answered. The pages move under it for as long as the box is
    /// joined, in reach or not.
    pub(crate) fn joined_gateway(&self) -> Option<serde_json::Value> {
        let url = read_state(&self.paths.state_file()).into_managed_by()?;
        let status = self.edge_cached();
        let name = status
            .edges()
            .iter()
            .find(|edge| *edge.url() == url)
            .map(|edge| edge.member().clone().unwrap_or_else(|| edge.name().clone()));
        Some(serde_json::json!({ "url": url, "name": name }))
    }

    /// Tell `losos-registrar announce` whether to say on its heartbeats that
    /// the edge manages this box (`$LOSOS_EDGE_MANAGED_FILE`, which
    /// modules/proxy.nix passes as `--managed-file`). The file only lets the
    /// edge show the box's settings; what the edge may do is decided here, on
    /// every call, by [`IoLosos::edge_manager_active`].
    pub(crate) fn publish_managed(&self) {
        let Some(file) = std::env::var_os("LOSOS_EDGE_MANAGED_FILE").filter(|v| !v.is_empty())
        else {
            return;
        };
        let file = PathBuf::from(file);
        let written = match (self.edge_manager_active(), file.exists()) {
            (true, false) => atomic_write(&file, b"1\n"),
            (false, true) => remove_if_present(&file),
            _ => Ok(()),
        };
        if let Err(error) = written {
            tracing::error!(%error, path = %file.display(), "could not update the managed marker");
        }
    }

    /// The gateways an administrator picked: the one they connected to and
    /// the one in the configuration, unless they left it since.
    pub(super) fn picked(&self) -> Vec<String> {
        let configured = std::env::var("LOSOS_EDGE_URL").ok();
        let left = self.left();
        self.edge_prefer()
            .into_iter()
            .chain(configured)
            .filter(|url| !url.trim().is_empty() && !left.holds(url.trim()))
            .collect()
    }

    fn left_file(&self) -> PathBuf {
        self.paths.state_dir.join("edge-left")
    }

    /// The gateways an administrator left, out of the automatic choice.
    pub(super) fn left(&self) -> Left {
        std::fs::read_to_string(self.left_file())
            .map_or_else(|_| Left::default(), |text| Left::parse(&text))
    }

    /// Change that list by the last scan, and write it down.
    pub(super) fn edit_left(
        &self,
        edit: impl FnOnce(&mut Left, &EdgeStatus),
    ) -> anyhow::Result<()> {
        let mut left = self.left();
        edit(&mut left, &self.edge_cached());
        if left.is_empty() {
            return remove_if_present(&self.left_file());
        }
        atomic_write(&self.left_file(), left.render().as_bytes())
    }

    /// Leave the gateway this box joined or uses, and settle anew.
    pub(super) fn leave_gateway(&self) -> anyhow::Result<()> {
        let status = self.edge_cached();
        let used = status
            .path()
            .as_ref()
            .filter(|path| path.tier() == Tier::Secondary)
            .map(|path| path.url().clone());
        let joined = read_state(&self.paths.state_file()).into_managed_by();
        self.edit_left(|left, status| {
            for url in self.edge_prefer().into_iter().chain(joined).chain(used) {
                left.leave(&url, status);
            }
        })?;
        remove_if_present(&self.edge_cluster_file())?;
        remove_if_present(&self.edge_prefer_file())
    }
}
