//! The gates an Apply passes before it turns on what needs an edge. Each
//! refuses *turning on* only: an owner changing the hostname during an outage
//! must not be told off about storage, and switching off always works.

use losos_edge_path::EdgeStatus;
use losos_state_core::model::Settings;

use crate::{EdgeRequired, EdgelessRefusal, LocalGatewayRequired};

/// The gates, by what they guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate;

impl Gate {
    /// The sharing setting that needs an edge, when it is being *turned on*.
    /// `cluster.enable` and `cluster.shareCompute` do not count: the Docker
    /// Swarm mesh joins over the LAN with no edge.
    fn turning_on(current: &Settings, desired: &Settings) -> Option<&'static str> {
        if desired.sharing_my_storage.on() && !current.sharing_my_storage.on() {
            return Some("losos.sharingMyStorage");
        }
        None
    }

    /// `Ok` when `desired` turns no storage sharing on, or an edge is
    /// reachable.
    ///
    /// # Errors
    /// Names the first setting that cannot be turned on.
    pub fn sharing(
        current: &Settings,
        desired: &Settings,
        edge: &EdgeStatus,
    ) -> Result<(), EdgeRequired> {
        match Self::turning_on(current, desired) {
            Some(setting) if !edge.reachable => Err(EdgeRequired { setting }),
            _ => Ok(()),
        }
    }

    /// On an edgeless box, nothing that needs an edge may be turned on. The
    /// Docker Swarm mesh does not: it joins on the LAN.
    ///
    /// # Errors
    /// Names the first setting that cannot be turned on.
    pub fn edgeless(
        current: &Settings,
        desired: &Settings,
        edgeless: bool,
    ) -> Result<(), EdgelessRefusal> {
        if !edgeless {
            return Ok(());
        }
        if let Some(setting) = Self::turning_on(current, desired) {
            return Err(EdgelessRefusal { setting });
        }
        if desired.sharing_locally.on() && !current.sharing_locally.on() {
            return Err(EdgelessRefusal {
                setting: "losos.sharingLocally",
            });
        }
        if desired.proxy_enable.on() && !current.proxy_enable.on() {
            return Err(EdgelessRefusal {
                setting: "losos.edgeGateway.tunnel.enable",
            });
        }
        if desired.lend_enable.on() && !current.lend_enable.on() {
            return Err(EdgelessRefusal {
                setting: "losos.inference.lend.enable",
            });
        }
        Ok(())
    }

    /// `Ok` unless `desired` turns `losos.sharingLocally` on while no local
    /// edge gateway answers.
    ///
    /// # Errors
    /// [`LocalGatewayRequired`].
    pub fn local(
        current: &Settings,
        desired: &Settings,
        edge: &EdgeStatus,
    ) -> Result<(), LocalGatewayRequired> {
        if desired.sharing_locally.on() && !current.sharing_locally.on() && !edge.local_gateway() {
            return Err(LocalGatewayRequired);
        }
        Ok(())
    }
}
