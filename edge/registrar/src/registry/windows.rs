//! When each box lends its processor.

use super::Registry;
use crate::error::RegistryError;
use crate::window::ComputeWindow;
use std::collections::{BTreeMap, HashSet};

impl Registry {
    /// Record what an appliance told `/cluster/join` about sharing its compute.
    /// Returns `true` if anything changed, so the handler knows whether to kick
    /// the reconciler.
    // Deliberately independent of whether the id has a tenant record: see the
    // module header. A box may join the mesh before — or without — registering
    // for a master-proxy tunnel, and losing its window in that case would be
    // silent, because `losos-mesh-join.service` is a `RemainAfterExit` oneshot
    // that never runs again until the next boot.
    pub(crate) async fn set_compute_window(
        &self,
        node_name: &str,
        window: ComputeWindow,
    ) -> Result<bool, RegistryError> {
        let mut st = self.inner.lock().await;
        if st.windows.get(node_name) == Some(&window) {
            return Ok(false);
        }
        st.windows.insert(node_name.to_string(), window);
        self.persist_locked(&st).await?;
        Ok(true)
    }

    /// Snapshot the compute windows for the reconciler to publish.
    #[must_use]
    pub async fn compute_windows(&self) -> BTreeMap<String, ComputeWindow> {
        self.inner.lock().await.windows.clone()
    }

    /// Drop every compute window whose node name is not in `keep`, and
    /// persist if that removed anything.
    // The operator whitelist is the authority for hostnames and for tunnels,
    // and it is the authority here too: a tenant the operator has deleted from
    // `losos.edgeGateway.tenants` must not keep steering the taint on a node it owns.
    // Without this the map only ever grows, since nothing else ages a window
    // out — a window has no `last_seen` and outlives the heartbeat TTL by
    // design.
    pub(crate) async fn retain_windows(&self, keep: &HashSet<&str>) -> Result<bool, RegistryError> {
        let mut st = self.inner.lock().await;
        let before = st.windows.len();
        st.windows.retain(|node, _| keep.contains(node.as_str()));
        if st.windows.len() == before {
            return Ok(false);
        }
        self.persist_locked(&st).await?;
        Ok(true)
    }
}
