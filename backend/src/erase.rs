//! Backups, restores, and the full erase, as commands over [`Losos`].
//!
//! # Two kinds of reset
//!
//! `factory-reset` ([`crate::losos::cmd_factory_reset`]) puts the settings
//! back and keeps everything else: files, apps, the owner. This module adds
//! the other kind, an **erase**: the box ends up as it was on its first boot,
//! with no files, no accounts, no settings and no owner, waiting for the
//! setup wizard. Only the system itself and the installer's own facts (which
//! drives, which firmware, how the disk unlocks) stay, so it boots.
//!
//! # The order, and where it can still be stopped
//!
//! ```text
//!   backingUp ──► waiting ──► leaving ──► resetting ──► restarting ──► (wiped at boot)
//!       │            │
//!       └── cancel ──┘      nothing outside the box has changed yet
//! ```
//!
//!  1. **backingUp** (when asked for): a fresh backup to the owner's bucket
//!     (`crate::backup`). If it fails, the erase stops in `failed` and
//!     nothing is touched: an erase that was meant to come with a backup
//!     never goes ahead without one.
//!  2. **waiting**: a countdown, `losos.reset.graceMinutes` long. Cancel is
//!     one click from any screen of the admin UI. Nothing has happened yet
//!     that cannot be taken back.
//!  3. **leaving**: the box gives up what it holds outside itself, while it
//!     still has the credentials to: its custom domains on the edge, its open
//!     market listings, and its place in the edge's registry. Best effort and
//!     counted ([`Outside`]); a box with no edge skips it.
//!  4. **resetting**: the default settings are written and committed, and
//!     the box rebuilds into them, so the system the wipe boots into is the
//!     factory one.
//!  5. **restarting**: a marker is left on `/persist` and the box reboots.
//!     `losos-factory-wipe.service` (`modules/backup.nix`) finds the marker
//!     early in the next boot, before any service that owns data has
//!     started, and deletes the data, the secrets and this file with them.
//!
//! The countdown sits *before* the edge is told anything on purpose: a
//! cancelled erase must leave the box exactly as it was, domains and all.
//!
//! # The tick
//!
//! Every step past the first is driven by [`tick`], which lososd calls on a
//! short cadence from its own thread and which reads everything it needs out
//! of `state.json`. A rebuild restarts lososd halfway through step 4; the
//! new process picks the erase up where the file says it is.

use crate::backup::{Busy, Door, Invalid, Job, JobState, Kind};
use crate::losos::Losos;
use crate::market::{Op, Outcome};
use crate::model::RebuildState;
use crate::supervisor::{Poll, MAX_UNKNOWN_POLLS};
use losos_state_core::erase::Erase;
use serde_json::{json, Value};

pub use losos_state_core::erase::{Outside, Phase};

/// How often lososd drives [`tick`].
pub const TICK_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// Rebuild message for the erase's settings reset.
const MSG_ERASE_RESET: &str = "erase: resetting settings";
/// Rebuild message for applying the settings a restore brought back.
const MSG_RESTORED: &str = "restore: applying the restored settings";

// ── Backups and restores ────────────────────────────────────────────────

/// Start `kind`'s unit for a fresh job and record it as running.
fn start_job<L: Losos>(l: &mut L, kind: Kind) -> anyhow::Result<String> {
    let job = l.next_job_id()?;
    let now = l.now();
    let mut s = l.load_state()?;
    s.set_backup_job(Some(
        Job::build()
            .kind(kind)
            .id(job.clone())
            .state(JobState::Running)
            .started_at(now)
            .finished_at(None)
            .message(String::new())
            .unknown_polls(0)
            .done(),
    ));
    l.save_state(&s)?;
    if let Err(e) = l.start_backup_job(kind, &job) {
        let mut s = l.load_state()?;
        if let Some(j) = s.backup_job_mut().as_mut() {
            j.set_state(JobState::Failed);
            j.set_finished_at(Some(now));
            j.set_message(format!("{} did not start", kind.as_str()));
        }
        l.save_state(&s)?;
        return Err(e.context(format!("starting the {} unit", kind.as_str())));
    }
    Ok(job)
}

/// Refuse a new job while anything that conflicts with it is going on.
fn ensure_idle<L: Losos>(l: &mut L) -> anyhow::Result<()> {
    let s = l.load_state()?;
    if s.erase().is_some() {
        return Err(Busy::new("the box is being erased").into());
    }
    if s.backup_job().as_ref().is_some_and(Job::running) {
        return Err(Busy::new("a backup or restore is already running").into());
    }
    if s.rebuild()
        .as_ref()
        .is_some_and(|r| r.state() == RebuildState::Building)
    {
        return Err(Busy::new("a change is being applied; try again when it is done").into());
    }
    Ok(())
}

/// `GET /api/backup`: the bucket (without its secret), the last backup, the
/// current job, and any erase under way.
pub(crate) fn cmd_backup<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    let target = l.backup_target()?;
    let last = l.backup_report()?;
    let s = l.load_state()?;
    let now = l.now();
    Ok(json!({
        "target": target.as_ref().map(crate::backup::Target::public),
        "last": last,
        "job": s.backup_job(),
        "erase": s.erase().as_ref().map(|e| e.view(now)),
        "lastErase": l.read_erase_report()?,
        "graceSeconds": l.erase_grace_secs(),
    }))
}

/// `POST /api/backup/target`: set the bucket. The secret may be left out to
/// keep the stored one.
pub(crate) fn cmd_backup_target<L: Losos>(
    l: &mut L,
    input: crate::backup::TargetInput,
) -> anyhow::Result<Value> {
    if l.load_state()?
        .backup_job()
        .as_ref()
        .is_some_and(Job::running)
    {
        return Err(
            Busy::new("a backup or restore is running; change the bucket when it is done").into(),
        );
    }
    let stored = l.backup_target()?;
    let target = crate::backup::Target::from_input(input, stored.as_ref())?;
    l.write_backup_target(Some(&target))?;
    Ok(json!({ "target": target.public() }))
}

/// `POST /api/backup/target/bought`: keep the backups on storage bought on
/// the mesh instead of a bucket. The door's key is set at the edge first,
/// from this box's recovery code. An order the edge does not let this box
/// key (another box bought it: a new box restoring the old one's backups),
/// or one chosen while no official edge is in reach, is kept all the same:
/// a restore's code opens a door keyed before, and choosing it again keys
/// it once the edge answers.
pub(crate) fn cmd_backup_target_bought<L: Losos>(l: &mut L, order: &str) -> anyhow::Result<Value> {
    if l.load_state()?
        .backup_job()
        .as_ref()
        .is_some_and(Job::running)
    {
        return Err(Busy::new(
            "a backup or restore is running; change where backups go when it is done",
        )
        .into());
    }
    let Some(config) = l.market_config() else {
        return Err(Invalid::Said("this box has no edge to keep backups on").into());
    };
    let target = crate::backup::Target::on_mesh(order, config.registrar_url())?;
    let code = l.recovery_code()?;
    let door = Door::key(&Door::new(order).secret(code.code()));
    let op = crate::market::Op::StorageDoor {
        order_id: order.to_string(),
        door,
    };
    let keyed = match crate::losos::cmd_market_op(l, &op) {
        Ok(_) => true,
        Err(e)
            if e.downcast_ref::<crate::market::Refused>().is_some()
                || e.downcast_ref::<crate::edge::OfficialEdgeRequired>()
                    .is_some() =>
        {
            false
        }
        Err(e) => return Err(e),
    };
    l.write_backup_target(Some(&target))?;
    Ok(json!({ "target": target.public(), "keyed": keyed }))
}

/// `DELETE /api/backup/target`: forget the bucket. The backups in it stay
/// where they are; only this box stops writing there.
pub(crate) fn cmd_backup_target_clear<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    let s = l.load_state()?;
    if s.backup_job().as_ref().is_some_and(Job::running) {
        return Err(
            Busy::new("a backup or restore is running; change the bucket when it is done").into(),
        );
    }
    if s.erase().as_ref().is_some_and(Erase::backup) {
        return Err(Busy::new("the erase under way is backing up to this bucket").into());
    }
    l.write_backup_target(None)?;
    Ok(json!({ "target": null }))
}

/// `POST /api/backup/run`: back up now.
pub(crate) fn cmd_backup_run<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    ensure_idle(l)?;
    if l.backup_target()?.is_none() {
        return Err(Invalid::Said("set up a bucket first").into());
    }
    // The repository password is the recovery code; make sure there is one
    // before the script goes looking for it.
    l.recovery_code()?;
    let job = start_job(l, Kind::Backup)?;
    Ok(json!({ "job": job }))
}

/// `POST /api/backup/restore`: pull the latest backup back, opened with the
/// recovery code of the box that made it.
pub(crate) fn cmd_restore<L: Losos>(l: &mut L, code: &str) -> anyhow::Result<Value> {
    let Some(code) = crate::recovery::Code::typed(code) else {
        return Err(Invalid::Said(
            "a recovery code looks like 0f8fad5b-d9cb-469f-a165-70867728950e",
        )
        .into());
    };
    ensure_idle(l)?;
    if l.backup_target()?.is_none() {
        return Err(Invalid::Said("set up the bucket the backup is in first").into());
    }
    l.write_restore_code(Some(&code))?;
    match start_job(l, Kind::Restore) {
        Ok(job) => Ok(json!({ "job": job })),
        Err(e) => {
            l.write_restore_code(None)?;
            Err(e)
        }
    }
}

/// Follow the running job, if any, to its outcome.
fn poll_job<L: Losos>(l: &mut L) -> anyhow::Result<()> {
    let mut s = l.load_state()?;
    let Some(job) = s.backup_job_mut().as_mut() else {
        return Ok(());
    };
    if !job.running() {
        return Ok(());
    }
    let (kind, id) = (job.kind(), job.id().clone());
    let now = l.now();
    let outcome = match l.poll_backup_job(kind, &id) {
        Poll::Wait => {
            if job.unknown_polls() != 0 {
                job.set_unknown_polls(0);
                l.save_state(&s)?;
            }
            return Ok(());
        }
        // The unit is not visible yet, or systemctl hiccuped: give it the
        // same grace a rebuild gets, counted in the job so a restart of
        // lososd does not reset it.
        Poll::Unknown => {
            *job.unknown_polls_mut() += 1;
            if job.unknown_polls() < MAX_UNKNOWN_POLLS {
                l.save_state(&s)?;
                return Ok(());
            }
            Err("lost track of the job".to_string())
        }
        Poll::Done(0) => Ok(()),
        Poll::Done(code) => {
            let tail = l.backup_log_tail();
            Err(crate::backup::explain_failure(kind, code, &tail))
        }
    };
    let job = s.backup_job_mut().as_mut().expect("checked above");
    job.set_finished_at(Some(now));
    match outcome {
        Ok(()) => job.set_state(JobState::Done),
        Err(message) => {
            job.set_state(JobState::Failed);
            job.set_message(message);
        }
    }
    let done = *job.state() == JobState::Done;
    l.save_state(&s)?;
    if kind == Kind::Restore {
        l.write_restore_code(None)?;
        if done {
            apply_restored_settings(l)?;
        }
    }
    Ok(())
}

/// Put back the settings a restore brought with it, through the same gates
/// an Apply passes, and rebuild into them. A backup made without settings,
/// or one whose settings this build does not accept, leaves the box on its
/// current ones and says so on the job.
fn apply_restored_settings<L: Losos>(l: &mut L) -> anyhow::Result<()> {
    let Some(body) = l.take_restored_overrides()? else {
        return Ok(());
    };
    let code = match check_restored(l, &body) {
        Ok(code) => code,
        Err(e) => {
            tracing::warn!(error = %e, "the restored settings were not applied");
            let mut s = l.load_state()?;
            if let Some(j) = s.backup_job_mut().as_mut() {
                j.set_message("the files are back; the settings in the backup did not fit this version and were left as they are".to_string());
            }
            return l.save_state(&s);
        }
    };
    let before = l.read_overrides()?;
    let code = crate::unlock_server::UnlockServer::kept(&before, &code);
    if before == code {
        return Ok(());
    }
    l.write_overrides(&code)?;
    crate::losos::commit_settings(l, "Restore", &before, &code);
    crate::losos::queue_rebuild(l, MSG_RESTORED)?;
    Ok(())
}

/// The gates an Apply passes, for a body that came out of a backup.
fn check_restored<L: Losos>(l: &mut L, body: &str) -> anyhow::Result<String> {
    let code = crate::overrides::Overrides::new(body).check_apply();
    let code = code.map_err(|e| anyhow::anyhow!(e))?.to_string();
    if let Some(doc) = l.read_options_doc()? {
        doc.check_body(&code)?;
    }
    Ok(code)
}

// ── The erase ───────────────────────────────────────────────────────────

/// `POST /api/erase`: start an erase, with or without a backup first.
pub(crate) fn cmd_erase<L: Losos>(l: &mut L, backup: bool) -> anyhow::Result<Value> {
    ensure_idle(l)?;
    let now = l.now();
    let erase = if backup {
        if l.backup_target()?.is_none() {
            return Err(Invalid::Said("set up a bucket first, or erase without a backup").into());
        }
        l.recovery_code()?;
        let job = start_job(l, Kind::Backup)?;
        Erase::build()
            .phase(Phase::BackingUp)
            .backup(backup)
            .started_at(now)
            .deadline(None)
            .job(Some(job))
            .message(String::new())
            .outside(Outside::default())
            .done()
    } else {
        Erase::build()
            .phase(Phase::Waiting)
            .backup(backup)
            .started_at(now)
            .deadline(Some(now + l.erase_grace_secs()))
            .job(None)
            .message(String::new())
            .outside(Outside::default())
            .done()
    };
    let mut s = l.load_state()?;
    s.set_erase(Some(erase.clone()));
    l.save_state(&s)?;
    tracing::warn!(backup, "erase started");
    Ok(json!({ "erase": erase.view(now) }))
}

/// `POST /api/erase/cancel`: stop an erase that has not reached the edge
/// yet, or dismiss one that failed.
pub(crate) fn cmd_erase_cancel<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    let mut s = l.load_state()?;
    let Some(e) = s.erase().clone() else {
        return Ok(json!({ "erase": null }));
    };
    if !e.phase().cancellable() {
        return Err(Busy::new(
            "the box has already started leaving its edge and can no longer be stopped",
        )
        .into());
    }
    if e.phase() == Phase::BackingUp {
        if let Some(job) = s.backup_job_mut().as_mut().filter(|j| j.running()) {
            let (kind, id) = (job.kind(), job.id().clone());
            job.set_state(JobState::Cancelled);
            job.set_finished_at(Some(l.now()));
            if let Err(err) = l.stop_backup_job(kind, &id) {
                tracing::warn!(error = ?err, "could not stop the backup unit");
            }
        }
    }
    s.set_erase(None);
    l.save_state(&s)?;
    tracing::warn!("erase cancelled");
    Ok(json!({ "erase": null }))
}

/// The ids of the box's open market listings, `None` with no market.
fn open_listings<L: Losos>(l: &mut L) -> Result<Option<Vec<String>>, ()> {
    match l.market_request(&Op::Account) {
        Ok(Outcome::Reply(account)) => Ok(Some(
            account["listings"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|x| x["active"].as_bool() == Some(true))
                .filter_map(|x| x["id"].as_str().map(str::to_string))
                .collect(),
        )),
        Ok(Outcome::Unavailable) => Ok(None),
        Err(_) => Err(()),
    }
}

/// Close every open listing of the box's, for schizo mode
/// (`crate::schizo`): how many closed, and whether that was all of them.
pub fn close_listings<L: Losos>(l: &mut L) -> (u32, bool) {
    let Ok(open) = open_listings(l) else {
        return (0, false);
    };
    let mut closed = 0;
    let mut all = true;
    for listing_id in open.unwrap_or_default() {
        match l.market_request(&Op::Close { listing_id }) {
            Ok(Outcome::Reply(_)) => closed += 1,
            _ => all = false,
        }
    }
    (closed, all)
}

/// Give up what the box holds on its edge: domains, listings, the registry
/// entry. Every step is tried whatever the one before it did.
fn leave_edge<L: Losos>(l: &mut L) -> Outside {
    let mut out = Outside::default();
    match l.market_request(&Op::Domains) {
        Ok(Outcome::Reply(view)) => {
            out.set_had_edge(true);
            let names: Vec<String> = view["domains"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|d| d["domain"].as_str())
                .filter(|d| crate::market::Name::is_domain(d))
                .map(str::to_string)
                .collect();
            for domain in names {
                match l.market_request(&Op::DomainRemove { domain }) {
                    Ok(Outcome::Reply(_)) => *out.domains_removed_mut() += 1,
                    _ => push_once(out.problems_mut(), "domains"),
                }
            }
            // The edge keeps publishing a bound wallet at the box's names
            // after the box deregisters, so the names would go on paying the
            // old owner.
            if view["wallet"].is_object() {
                let unbind = Op::DomainWallet {
                    address: None,
                    signature: None,
                };
                if !matches!(l.market_request(&unbind), Ok(Outcome::Reply(_))) {
                    push_once(out.problems_mut(), "wallet");
                }
            }
        }
        Ok(Outcome::Unavailable) => {}
        Err(_) => push_once(out.problems_mut(), "domains"),
    }
    match open_listings(l) {
        Ok(Some(open)) => {
            out.set_had_edge(true);
            for listing_id in open {
                match l.market_request(&Op::Close { listing_id }) {
                    Ok(Outcome::Reply(_)) => *out.listings_closed_mut() += 1,
                    _ => push_once(out.problems_mut(), "listings"),
                }
            }
        }
        Ok(None) => {}
        Err(()) => push_once(out.problems_mut(), "listings"),
    }
    match l.market_request(&Op::Deregister) {
        Ok(Outcome::Reply(_)) => {
            out.set_had_edge(true);
            out.set_left_edge(true);
        }
        Ok(Outcome::Unavailable) => {}
        Err(_) => {
            out.set_had_edge(true);
            push_once(out.problems_mut(), "registry");
        }
    }
    out
}

fn push_once(v: &mut Vec<String>, what: &str) {
    if !v.iter().any(|x| x == what) {
        v.push(what.to_string());
    }
}

fn save_erase<L: Losos>(l: &mut L, e: &Erase) -> anyhow::Result<()> {
    let mut s = l.load_state()?;
    s.set_erase(Some(e.clone()));
    l.save_state(&s)
}

/// Move an erase one step on, if its time has come.
fn drive_erase<L: Losos>(l: &mut L) -> anyhow::Result<()> {
    let s = l.load_state()?;
    let Some(mut e) = s.erase().clone() else {
        return Ok(());
    };
    let now = l.now();
    match e.phase() {
        Phase::BackingUp => {
            let job = s
                .backup_job()
                .as_ref()
                .filter(|j| Some(j.id()) == e.job().as_ref());
            match job.map(Job::state) {
                Some(JobState::Running) => {}
                Some(JobState::Done) => {
                    e.set_phase(Phase::Waiting);
                    e.set_deadline(Some(now + l.erase_grace_secs()));
                    save_erase(l, &e)?;
                }
                other => {
                    let why = job.map_or_default(|j| j.message().clone());
                    e.set_phase(Phase::Failed);
                    e.set_message(if other == Some(&JobState::Cancelled) || why.is_empty() {
                        "the backup did not finish, so nothing was erased".to_string()
                    } else {
                        format!("the backup did not finish, so nothing was erased: {why}")
                    });
                    save_erase(l, &e)?;
                }
            }
        }
        Phase::Waiting => {
            if e.deadline().is_some_and(|d| now >= d) {
                e.set_phase(Phase::Leaving);
                save_erase(l, &e)?;
                leave_and_reset(l, e)?;
            }
        }
        // lososd stopped partway through leaving: every step is safe to
        // repeat (a removed domain is not listed again), so do it again.
        Phase::Leaving => leave_and_reset(l, e)?,
        Phase::Resetting => {
            let building = s.rebuild().as_ref().is_some_and(|r| {
                Some(r.job()) == e.job().as_ref() && r.state() == RebuildState::Building
            });
            if !building {
                // A failed rebuild does not hold the erase back: the data
                // goes either way, and the defaults are already written, so
                // the next rebuild (the nightly one at the latest) reaches
                // them.
                e.set_phase(Phase::Restarting);
                e.outside_mut().set_erased_at(now);
                save_erase(l, &e)?;
                if let Err(err) = l.write_erase_report(e.outside()) {
                    tracing::warn!(error = ?err, "could not keep the erase report");
                }
                tracing::warn!("erase: restarting into the wipe");
                if let Err(err) = l.wipe_and_reboot() {
                    e.set_message(
                        "the box could not restart itself; switch it off and on again to finish"
                            .to_string(),
                    );
                    save_erase(l, &e)?;
                    return Err(err.context("restarting into the wipe"));
                }
            }
        }
        Phase::Restarting | Phase::Failed => {}
    }
    Ok(())
}

fn leave_and_reset<L: Losos>(l: &mut L, mut e: Erase) -> anyhow::Result<()> {
    e.set_outside(leave_edge(l));
    e.set_phase(Phase::Resetting);
    save_erase(l, &e)?;
    let before = l.read_overrides()?;
    // The next owner gets a box with a name of its own, drawn afresh.
    let defaults = crate::host_name::HostName::pick(rand::random())
        .write_into(crate::overrides::Overrides::shipped());
    l.write_overrides(&defaults)?;
    crate::losos::commit_settings(l, "Erase", &before, &defaults);
    let job = crate::losos::queue_rebuild(l, MSG_ERASE_RESET)?;
    e.set_job(Some(job));
    save_erase(l, &e)
}

/// One step of everything this module drives: the running job, then the
/// erase. lososd calls it every [`TICK_EVERY`].
pub(crate) fn tick<L: Losos>(l: &mut L) -> anyhow::Result<()> {
    poll_job(l)?;
    drive_erase(l)
}

#[cfg(test)]
mod tests;
