//! The disks the box runs from, and what adding one more runs.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

/// What the box knows about its own disks.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set, edit(disks, transports), with(disks, transports), build)]
pub struct System {
    /// Whole disks the box lives on: the parents of its volume group's
    /// physical volumes and of `/boot`.
    disks: Vec<String>,
    /// Their transports, `None` for a disk lsblk names none for (virtio).
    transports: Vec<Option<String>>,
    /// Physical volumes in no volume group: an add that stopped after
    /// `pvcreate`. Such a disk holds nothing, and the next add takes it up
    /// at `vgextend`. An LVM disk of any group stays refused.
    unused: Vec<String>,
}

impl System {
    /// The physical volumes no group uses, the box's own disks left empty.
    /// `run` runs a program and hands back its output.
    ///
    /// # Errors
    /// When `run` fails.
    pub fn probed(
        run: impl FnOnce(&str, &[&str]) -> anyhow::Result<String>,
    ) -> anyhow::Result<Self> {
        // `pv_in_use` is set on a disk whose own group is missing here.
        let free = "vg_name=\"\" && pv_in_use=0";
        let found = run("pvs", &["--noheadings", "-o", "pv_name", "--select", free])?;
        Ok(System {
            unused: found.split_whitespace().map(ToString::to_string).collect(),
            ..System::default()
        })
    }

    /// Whether `signature` on the disk is only what an unfinished add left.
    pub(super) fn unfinished(&self, path: &str, signature: &str) -> bool {
        signature == "LVM2_member" && self.unused.iter().any(|volume| volume == path)
    }

    /// The commands that add `path` to the volume group `group`, in order,
    /// as argv. No `--yes`: if pvcreate finds anything after all, it asks,
    /// finds no terminal, and refuses.
    #[must_use]
    pub fn plan(&self, group: &str, path: &str) -> Vec<Vec<String>> {
        let label = vec!["pvcreate".into(), path.into()];
        let join = vec!["vgextend".into(), group.into(), path.into()];
        if self.unused.iter().any(|volume| volume == path) {
            vec![join]
        } else {
            vec![label, join]
        }
    }
}
