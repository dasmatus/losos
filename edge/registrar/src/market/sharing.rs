//! Which appliances share what right now, as the edge knows it from
//! `/cluster/join`. The market only sells what an owner already gives the
//! mesh: storage while the node is enrolled, compute while it also shares
//! compute, and only while the operator keeps the tenant's `market` bit on.

use std::collections::{BTreeMap, BTreeSet};

use super::Kind;

/// The sellers enrolled, sharing compute and hosting machines, rebuilt from
/// the registry on every call.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Sharing {
    enrolled: BTreeSet<String>,
    compute: BTreeSet<String>,
    vms: BTreeSet<String>,
}

impl Sharing {
    #[must_use]
    pub fn from_windows(windows: &BTreeMap<String, crate::window::ComputeWindow>) -> Self {
        Self {
            enrolled: windows.keys().cloned().collect(),
            compute: windows
                .iter()
                .filter(|(_, w)| w.share_compute)
                .map(|(k, _)| k.clone())
                .collect(),
            vms: windows
                .iter()
                .filter(|(_, w)| w.host_vms)
                .map(|(k, _)| k.clone())
                .collect(),
        }
    }

    /// Keep only the sellers `permitted` accepts: the tenants whose `market`
    /// bit is on right now.
    #[must_use]
    pub fn only_sellers(mut self, permitted: impl Fn(&str) -> bool) -> Self {
        self.enrolled.retain(|seller| permitted(seller));
        self.compute.retain(|seller| permitted(seller));
        self.vms.retain(|seller| permitted(seller));
        self
    }

    #[must_use]
    pub fn allows(&self, seller: &str, kind: Kind) -> bool {
        match kind {
            Kind::Storage => self.enrolled.contains(seller),
            Kind::Compute => self.compute.contains(seller),
            Kind::Vm => self.vms.contains(seller),
        }
    }
}
