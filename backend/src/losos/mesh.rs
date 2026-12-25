//! The mesh's configuration folder sync (`crate::autoprovision`), signed.
//!
//! The folder is a hivemind folder every autoprovision box holds
//! ([`crate::mesh_folder`]). A take is refused unless the newest copy's
//! signature verifies against a trusted key ([`crate::mesh_sign`]), its
//! signed time is neither ahead of the clock nor older than what the box
//! has, and it keeps every held setting ([`crate::mesh_sign::Held`]). This
//! box writes only its own copy, signed.

use super::heal::Commit;
use super::{gate_overrides, queue_rebuild, Losos, MSG_STARTED};
use crate::autoprovision::{Mark, Mesh, MeshPlan};
use crate::config_repo::{NotUp, Stamped, SyncReport};
use crate::host_name::HostName;
use crate::model::RebuildState;
use losos_states::State;
use serde_json::{json, Value};

mod head;
mod push;
#[cfg(test)]
mod tests;

use head::Head;

/// Keep `/etc/nixos` in step with the mesh's configuration mirror, once, and
/// report (the daemon's reconciler on the config sync's thread). Every way
/// it can fail is a *report*: no paired box in reach is the mesh's usual
/// state, not a fault of the box.
pub(crate) fn cmd_mesh_sync<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    let report = mesh_once(l);
    l.save_mesh_report(&report)?;
    let Some(mesh) = l.mesh_mirror() else {
        return Ok(json!({ "folder": null }));
    };
    Ok(json!({
        "folder": mesh.control(),
        "box": mesh.box_name(),
        "sync": report,
        "mark": l.mesh_mark()?,
    }))
}

fn mesh_once<L: Losos>(l: &mut L) -> SyncReport {
    let Some(mesh) = l.mesh_mirror() else {
        return Stamped::report(
            State::Off,
            "This box does not keep the mesh's configuration in step.",
        );
    };
    match try_mesh(l, &mesh) {
        Ok(report) => report,
        Err(e) if e.downcast_ref::<NotUp>().is_some() => {
            tracing::info!(reason = %e, "mesh sync: hivemind does not answer");
            Stamped::report(State::Unavailable, e.to_string())
        }
        Err(e) => {
            tracing::warn!(error = ?e, "mesh sync failed");
            Stamped::report(State::Error, format!("{e:#}"))
        }
    }
}

/// One mesh sync, in order: gather the folder and check every copy,
/// decide ([`MeshPlan::decide`]), then take the newest signed copy (checked,
/// gated, written, committed, rebuilt) or write this box's own, signed.
fn try_mesh<L: Losos>(l: &mut L, mesh: &Mesh) -> anyhow::Result<SyncReport> {
    // The mesh shares every setting but the name: each box keeps its own
    // (`crate::host_name`), and the folder carries the stock one.
    let own = l.read_overrides()?;
    let local = HostName::shared_view(&own);
    let head = Head::gather(l, mesh, &local)?;
    let mark = l.mesh_mark()?;
    let view = head.remote().map(|copy| HostName::shared_view(copy.text()));
    let remote = head
        .remote()
        .zip(view.as_deref())
        .map(|(copy, text)| copy.with_text(text));
    match MeshPlan::decide(&local, remote, mark.as_ref()) {
        MeshPlan::Nothing => {
            let mut short = None;
            if let Some((_, sha, signed)) = head.best() {
                let old = mark.unwrap_or_default();
                let at = old.at().max(Some(signed.at()));
                short = Some(sha.get(..10).unwrap_or(sha).to_string());
                l.save_mesh_mark(&old.with_sha(sha.clone()).with_text(local).with_at(at))?;
            }
            if let Some(why) = head.refusal() {
                tracing::warn!(reason = %why, "mesh sync: refused a copy in the folder");
                return Ok(Stamped::report(
                    State::Refused,
                    format!("A copy in the mesh's folder was not taken: {why}."),
                ));
            }
            Ok(Stamped::report(
                State::Ok,
                match short {
                    Some(short) => format!("The mesh has this box's configuration at {short}."),
                    None => "The mesh has no configuration to take yet.".to_string(),
                },
            ))
        }
        MeshPlan::Take => take(l, (&local, &own), &head, mark),
        MeshPlan::Push => push::Push::new(mesh).send(l, &local),
    }
}

fn take<L: Losos>(
    l: &mut L,
    (local, own): (&str, &str),
    head: &Head,
    mark: Option<Mark>,
) -> anyhow::Result<SyncReport> {
    // A state that cannot be read counts as building: writing under a
    // running rebuild's back is the one wrong thing this can do.
    let building = l.load_state().map_or(true, |state| {
        state
            .rebuild()
            .as_ref()
            .is_some_and(|rb| rb.state() == RebuildState::Building)
    });
    if building {
        return Ok(Stamped::report(
            State::Waiting,
            "A rebuild is running; the mesh's configuration is taken at the next sync.",
        ));
    }
    let now = i64::try_from(l.now()).unwrap_or(i64::MAX);
    let text = HostName::keep_in(head.remote().map_or("", |copy| copy.text()), own);
    let checked = head
        .check_take(local, now, mark.as_ref())
        .and_then(|signed| gate_overrides(l, &text).map(|()| signed));
    let signed = match checked {
        Ok(signed) => signed,
        Err(why) => {
            tracing::warn!(reason = %why, "mesh sync: refused the mirror's configuration");
            let also = head
                .refusal()
                .map_or_default(|r| format!(" Also left alone: {r}."));
            return Ok(Stamped::report(
                State::Refused,
                format!("The mesh's newest configuration was not taken: {why}.{also}"),
            ));
        }
    };
    let sha = head
        .best()
        .as_ref()
        .map_or_default(|(_, sha, _)| sha.clone());
    let (subject, body) = MeshPlan::take_message();
    l.write_overrides(&text)?;
    let commit = Commit::new(subject, body);
    let rebuilt = commit.make_for_a_build(l)?.is_some();
    l.save_mesh_mark(
        &Mark::build()
            .sha(sha)
            .text(HostName::shared_view(&text))
            .pushed_at(mark.and_then(|m| m.pushed_at()))
            .at(Some(signed.at()))
            .done(),
    )?;
    if rebuilt {
        queue_rebuild(l, MSG_STARTED)?;
        return Ok(Stamped::report(
            State::Ok,
            format!(
                "Took the mesh's configuration, signed by {}; rebuilding.",
                signed.box_name()
            ),
        ));
    }
    Ok(Stamped::report(
        State::Ok,
        "The mesh's configuration matches this box's.",
    ))
}
