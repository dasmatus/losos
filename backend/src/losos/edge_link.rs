//! The edge the box is linked to: what `GET /api/edge` says of it, and an
//! administrator moving the box to another gateway or cluster.

use super::{Losos, Managed};
use serde_json::{json, Value};

/// The box and its edge, as the API and the bus ask for them.
pub struct EdgeLink;

impl EdgeLink {
    /// What the daemon knows about edge proxies: `GET /api/edge`.
    pub(crate) fn document<L: Losos>(appliance: &mut L) -> anyhow::Result<Value> {
        let status = appliance.edge_status()?;
        let state = appliance.load_state()?;
        let mut out = status.to_json();
        out["manage"] = Managed::json(appliance, state.managed_by().as_deref(), &status);
        // Sharing the box turned off itself while no edge answered, and turns
        // back on once one does (`sharing_tick`).
        out["sharingPausedAt"] = json!(state.sharing_paused_at());
        // Whether the edge can read what passes through it.
        out["publicTls"] = serde_json::to_value(appliance.public_tls()?)?;
        // Built with no edge at all (modules/edgeless.nix): the Mesh pane says
        // so instead of "no edge gateway found".
        out["edgeless"] = json!(appliance.edgeless());
        // Searching / found / none, plus when the last browse finished. The
        // UI draws the animated look from this, never from a baked-in host.
        out["discovery"] =
            crate::edge::Discovery::json(&status, appliance.edge_scanning(), appliance.edgeless());
        // The gateway the owner connected to, if they did. Forget only names
        // this one; an auto-chosen path has none.
        out["preferredUrl"] = json!(appliance.edge_preferred());
        Ok(out)
    }

    /// The owner connects to an edge gateway in reach, or leaves the one in use
    /// (`POST /api/edge/path`, `{"url": null}`). The tunnel units follow at once.
    ///
    /// # Errors
    /// When `url` cannot be the path, or a custom domain holds the box elsewhere.
    pub fn path<L: Losos>(appliance: &mut L, url: Option<&str>) -> anyhow::Result<Value> {
        if let Some(picked) = url {
            crate::edge::Reach::connect(&appliance.edge_status()?, picked)?;
        } else if let Some(held) = appliance.edge_status()?.held() {
            return Err(crate::edge::HeldByDomain::new(held.clone()).into());
        }
        let status = appliance.set_edge_path(url)?;
        match url {
            Some(picked) => Managed::join(appliance, &status, &[picked.to_string()])?,
            None => Managed::leave(appliance)?,
        }
        Ok(json!({
            "cluster": status.cluster(),
            "path": status.path(),
            "preferredUrl": appliance.edge_preferred(),
        }))
    }

    /// The owner moves the box to another cluster in reach, or lets it settle
    /// anew (`POST /api/edge/cluster`, `{"cluster": null}`).
    ///
    /// # Errors
    /// When no gateway of the cluster answered the last scan.
    pub fn cluster<L: Losos>(appliance: &mut L, cluster: Option<&str>) -> anyhow::Result<Value> {
        let status = appliance.edge_status()?;
        match cluster {
            Some(name) => crate::edge::Reach::join(&status, name)?,
            None => {
                if let Some(url) = status.held() {
                    return Err(crate::edge::HeldByDomain::new(url.clone()).into());
                }
            }
        }
        let mut status = appliance.set_edge_cluster(cluster)?;
        if let (Some(_), Some(path)) = (cluster, status.path()) {
            // The gateway they moved it to is one they picked: what joins the box
            // once it answers, as after Connect.
            let picked = path.url().clone();
            status = appliance.set_edge_path(Some(&picked))?;
            Managed::join(appliance, &status, &[picked])?;
        }
        Ok(json!({ "cluster": status.cluster(), "path": status.path() }))
    }
}
