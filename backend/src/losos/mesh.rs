//! The mesh configuration mirror's sync (`crate::autoprovision`), signed.
//!
//! A take is refused unless the mirror head's `modules/overrides.nix.sig`
//! verifies against a trusted key ([`crate::mesh_sign`]), its signed time
//! is neither ahead of the clock nor older than what the box has, and it
//! keeps every held setting ([`crate::mesh_sign::Held`]). A push carries the
//! box's own signature.

use super::{gate_overrides, queue_rebuild, Losos, MSG_STARTED};
use crate::autoprovision::{
    mesh_push_message, mesh_take_message, plan_mesh, Mark, Mesh, MeshCommit, MeshPlan, BRANCH,
};
use crate::config_repo::{NotUp, SyncReport};
use crate::host_name::HostName;
use crate::model::RebuildState;
use serde_json::{json, Value};

mod head;
#[cfg(test)]
mod tests;

use head::Head;

/// Keep `/etc/nixos` in step with the mesh's configuration mirror, once, and
/// report (the daemon's reconciler on the config sync's thread). Every way
/// it can fail is a *report*: a mirror that is down is the mesh's usual
/// state, not a fault of the box.
pub(crate) fn cmd_mesh_sync<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    let report = mesh_once(l);
    l.save_mesh_report(&report)?;
    let Some(mesh) = l.mesh_mirror() else {
        return Ok(json!({ "mirror": null }));
    };
    Ok(json!({
        "mirror": mesh.url,
        "box": mesh.box_name,
        "sync": report,
        "mark": l.mesh_mark()?,
    }))
}

fn mesh_once<L: Losos>(l: &mut L) -> SyncReport {
    let Some(mesh) = l.mesh_mirror() else {
        return SyncReport::new(
            "off",
            "This box does not keep a mesh configuration mirror in step.",
        );
    };
    match try_mesh(l, &mesh) {
        Ok(report) => report,
        Err(e) if e.downcast_ref::<NotUp>().is_some() => {
            tracing::info!(reason = %e, "mesh sync: the mirror is not reachable");
            SyncReport::new("unavailable", e.to_string())
        }
        Err(e) => {
            tracing::warn!(error = ?e, "mesh sync failed");
            SyncReport::new("error", format!("{e:#}"))
        }
    }
}

/// One mesh sync, in order: fetch and check the head, decide
/// ([`plan_mesh`]), then take the mesh's word (checked, gated, written,
/// committed, rebuilt) or push this box's own word, signed.
fn try_mesh<L: Losos>(l: &mut L, mesh: &Mesh) -> anyhow::Result<SyncReport> {
    // The mesh shares every setting but the name: each box keeps its own
    // (`crate::host_name`), and the mirror carries the stock one.
    let own = l.read_overrides()?;
    let local = HostName::shared_view(&own);
    let head = Head::fetch(l, mesh)?;
    let mark = l.mesh_mark()?;
    let view = head.text.as_deref().map(HostName::shared_view);
    let remote = view
        .as_deref()
        .map(|t| (t, head.sha.as_deref().unwrap_or(""), head.at()));
    match plan_mesh(&local, remote, mark.as_ref()) {
        MeshPlan::Nothing => {
            // Only the head can have moved (equal texts); refresh the mark so
            // the next cycle sees it.
            if let Some(sha) = head.sha.as_deref() {
                let old = mark.unwrap_or_default();
                let at = old.at.max(head.signed.and_then(Result::ok).map(|s| s.at));
                l.save_mesh_mark(&Mark {
                    sha: sha.to_string(),
                    text: local,
                    at,
                    ..old
                })?;
            }
            Ok(SyncReport::new(
                "ok",
                match head.sha.as_deref().map(|h| h.get(..10).unwrap_or(h)) {
                    Some(short) => format!("The mesh has this box's configuration at {short}."),
                    None => "The mesh has no configuration to take yet.".to_string(),
                },
            ))
        }
        MeshPlan::Take => take(l, (&local, &own), head, mark),
        MeshPlan::Push => push(l, mesh, &local, head.sha.as_deref()),
    }
}

fn take<L: Losos>(
    l: &mut L,
    (local, own): (&str, &str),
    head: Head,
    mark: Option<Mark>,
) -> anyhow::Result<SyncReport> {
    // A state that cannot be read counts as building: writing under a
    // running rebuild's back is the one wrong thing this can do.
    let building = l.load_state().map_or(true, |state| {
        state
            .rebuild
            .is_some_and(|rb| rb.state == RebuildState::Building)
    });
    if building {
        return Ok(SyncReport::new(
            "waiting",
            "A rebuild is running; the mesh's configuration is taken at the next sync.",
        ));
    }
    let now = i64::try_from(l.now()).unwrap_or(i64::MAX);
    let text = HostName::keep_in(head.text.as_deref().unwrap_or_default(), own);
    let checked = head
        .check_take(local, now, mark.as_ref())
        .and_then(|signed| gate_overrides(l, &text).map(|()| signed));
    let signed = match checked {
        Ok(signed) => signed,
        Err(why) => {
            tracing::warn!(reason = %why, "mesh sync: refused the mirror's configuration");
            return Ok(SyncReport::new(
                "refused",
                format!("The mesh's configuration was not taken: {why}."),
            ));
        }
    };
    let (subject, body) = mesh_take_message();
    l.write_overrides(&text)?;
    let rebuilt = l.config_commit(&subject, &body)?.is_some();
    l.save_mesh_mark(&Mark {
        sha: head.sha.unwrap_or_default(),
        text: HostName::shared_view(&text),
        pushed_at: mark.and_then(|m| m.pushed_at),
        at: Some(signed.at),
    })?;
    if rebuilt {
        queue_rebuild(l, MSG_STARTED)?;
        return Ok(SyncReport::new(
            "ok",
            format!(
                "Took the mesh's configuration, signed by {}; rebuilding.",
                signed.box_name
            ),
        ));
    }
    Ok(SyncReport::new(
        "ok",
        "The mesh's configuration matches this box's.",
    ))
}

fn push<L: Losos>(
    l: &mut L,
    mesh: &Mesh,
    local: &str,
    base: Option<&str>,
) -> anyhow::Result<SyncReport> {
    let Some(key) = l.mesh_key()? else {
        anyhow::bail!(
            "this box has no mesh signing key (the mesh-config-key credential), so it cannot push"
        );
    };
    let box_head = l.config_head()?.map(|h| h.sha).unwrap_or_default();
    let at = i64::try_from(l.now()).unwrap_or(i64::MAX);
    let (subject, body) = mesh_push_message(&mesh.box_name, &box_head, at);
    let commit = MeshCommit {
        text: local.to_string(),
        seal: key.seal(local, &mesh.box_name, at),
        subject,
        body,
    };
    let pushed = l.mesh_push(&mesh.url, BRANCH, base, &commit)?;
    let short = pushed.get(..10).unwrap_or(&pushed).to_string();
    l.save_mesh_mark(&Mark {
        sha: pushed,
        text: local.to_string(),
        pushed_at: Some(at),
        at: Some(at),
    })?;
    Ok(SyncReport::new(
        "ok",
        format!("Pushed this box's configuration to the mirror as {short}, signed."),
    ))
}
