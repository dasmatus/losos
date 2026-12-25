//! `losos-ctl grow`: extend `/persist` into the volume group's free extents,
//! without unmounting it.
//!
//! The appliance stores `/nix` on `/persist` (impermanence binds
//! `/persist/nix` over `/nix`), so the store grows with every generation and
//! the 03:00 unattended rebuild is what eventually runs it out of room, on a
//! box with no shell to notice from. `modules/disko.nix` therefore leaves part
//! of the volume group unallocated (`losos.storage.fillPercent`), and this is
//! the command that claims it.
//!
//! The plan (lvextend with `+`, then `cryptsetup resize`, then `resize2fs`,
//! in that order) and its tests live in `losos-grow` (losos-project/common).
//! What stays here is this layout's device names and the message the owner
//! reads when there is nothing to grow into.

pub use losos_grow::{GrowAction, VgFree, Volume};

/// The device names this layout fixes. They are not configurable because
/// `modules/disko.nix` hard-codes them: the volume group is `persist-vg`, its
/// one logical volume is `persist`, and the opened LUKS mapping is
/// `/dev/mapper/persist`.
pub const VG: &str = "persist-vg";
pub const LV: &str = "persist";
pub const LUKS_NAME: &str = "persist";

/// The persistent volume, as `modules/disko.nix` lays it out.
#[must_use]
pub fn volume() -> Volume {
    Volume {
        group: VG.to_string(),
        logical: LV.to_string(),
        mapping: Some(LUKS_NAME.to_string()),
    }
}

/// Turn the volume group's free space into an ordered action list.
///
/// `Err` when there is nothing to do, rather than an empty plan, in words
/// that name this box's own setting.
///
/// # Errors
/// When the volume group has no free extents.
pub fn plan_grow(vg: VgFree, key_file: Option<&str>) -> Result<Vec<GrowAction>, String> {
    GrowAction::plan(&volume(), vg, key_file).map_err(|_| {
        format!(
            "{VG} has no free extents; nothing to grow into. \
             Add a disk (pvcreate + vgextend), or reinstall with a lower \
             losos.storage.fillPercent."
        )
    })
}

/// Render an action as the argv it becomes on this box's volume.
#[must_use]
pub fn action_argv(a: &GrowAction) -> Vec<String> {
    a.argv(&volume())
}

#[cfg(test)]
mod tests;
