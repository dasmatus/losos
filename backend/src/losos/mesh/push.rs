//! Writing this box's own copy of the configuration into the mesh's
//! folder, signed with its mesh key.

use super::Losos;
use crate::autoprovision::{Mark, Mesh};
use crate::config_repo::{Stamped, SyncReport};
use crate::mesh_folder::MeshCopy;
use losos_states::State;

/// This box's turn to speak in the mesh.
#[derive(losos_fields::Fields)]
#[fields(names(mesh), new)]
pub(super) struct Push<'a>(&'a Mesh);

impl Push<'_> {
    /// Write `local` as this box's copy, sealed, and mark it pushed.
    pub(super) fn send<L: Losos>(&self, losos: &mut L, local: &str) -> anyhow::Result<SyncReport> {
        let Some(key) = losos.mesh_key()? else {
            anyhow::bail!(
                "this box has no mesh signing key (the mesh-config-key credential), so it cannot push"
            );
        };
        let at = i64::try_from(losos.now()).unwrap_or(i64::MAX);
        let copy = MeshCopy::build()
            .box_name(self.0.box_name().clone())
            .text(local.to_string())
            .seal(Some(key.seal(local, self.0.box_name(), at)))
            .done();
        losos.mesh_publish(self.0, &copy)?;
        let sha = copy.sha();
        let short = sha.get(..10).unwrap_or(&sha).to_string();
        losos.save_mesh_mark(
            &Mark::build()
                .sha(sha)
                .text(local.to_string())
                .pushed_at(Some(at))
                .at(Some(at))
                .done(),
        )?;
        Ok(Stamped::report(
            State::Ok,
            format!("Pushed this box's configuration to the mesh's folder as {short}, signed."),
        ))
    }
}
