//! Writing this box's own copy of the configuration into the mesh's
//! folder, signed with its mesh key.

use super::Losos;
use crate::autoprovision::{Mark, Mesh};
use crate::config_repo::SyncReport;
use crate::mesh_folder::MeshCopy;

pub(super) fn push<L: Losos>(l: &mut L, mesh: &Mesh, local: &str) -> anyhow::Result<SyncReport> {
    let Some(key) = l.mesh_key()? else {
        anyhow::bail!(
            "this box has no mesh signing key (the mesh-config-key credential), so it cannot push"
        );
    };
    let at = i64::try_from(l.now()).unwrap_or(i64::MAX);
    let copy = MeshCopy {
        box_name: mesh.box_name.clone(),
        text: local.to_string(),
        seal: Some(key.seal(local, &mesh.box_name, at)),
    };
    l.mesh_publish(mesh, &copy)?;
    let sha = copy.sha();
    let short = sha.get(..10).unwrap_or(&sha).to_string();
    l.save_mesh_mark(&Mark {
        sha,
        text: local.to_string(),
        pushed_at: Some(at),
        at: Some(at),
    })?;
    Ok(SyncReport::new(
        "ok",
        format!("Pushed this box's configuration to the mesh's folder as {short}, signed."),
    ))
}
