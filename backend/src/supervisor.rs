//! Rebuild supervision: spawn a transient unit, watch it, record the outcome.
//!
//! A rebuild runs as a `systemd-run` transient unit rather than a child
//! process, because `nixos-rebuild switch` restarts `lososd` itself during
//! activation. A child would die with the daemon mid-rebuild; a transient unit
//! survives, and [`start_supervisor`] re-attaches a watcher to it when the new
//! daemon process comes up.
//!
//! The watcher, the poll, the log tail and the `systemd-run` call are
//! `losos-unit-watch` (losos-project/common). What stays here is LosOS's:
//! the unit's name, the `nixos-rebuild` command, and where the outcome goes
//! (`state.json`, under the state lock).
//!
//! **Do not add `--collect`.** The unit's `ExecMainStatus` has to stay readable
//! after it exits, which is how the exit code is recovered. Dead units are
//! cleaned up by the reboot anyway: the appliance root is a tmpfs.

use crate::io_backend::{read_state, write_state, IoLosos, Paths};
use crate::losos::unit_outcome;
use crate::model::RebuildState;
use losos_unit_watch::{End, LogBound, Patience, Record, Systemd, Tail, Watch};
use std::path::Path;
use std::thread::JoinHandle;

pub use losos_unit_watch::{Poll, Units};

/// How long a log line may be before the UI gets an unreadable wall of text.
pub const LOG_LINE_CAP: u64 = LogBound::LineChars.value();
/// Bytes of the tail of the rebuild log to consider.
pub const LOG_WINDOW: u64 = LogBound::WindowBytes.value();
/// Consecutive unreadable polls tolerated before the unit counts as gone.
pub const MAX_UNKNOWN_POLLS: u32 = Patience::UnknownPolls.count();

/// A rebuild's unit is this with the job id after it.
const UNIT_PREFIX: &str = "losos-rebuild-";

/// The transient unit name for a job.
#[must_use]
pub fn unit_name(job: &str) -> String {
    format!("{UNIT_PREFIX}{job}")
}

/// Last non-empty line of `lines`, trimmed and capped.
#[must_use]
pub fn last_log_line(lines: &[String]) -> String {
    Tail::last_line(lines)
}

/// Last non-empty line of the rebuild log, reading only its end.
#[must_use]
pub fn log_tail(path: &Path) -> String {
    Tail::of_file(path)
}

/// Interpret one `systemctl show --value -p ActiveState -p ExecMainStatus`
/// invocation. `None` is an invocation that could not be run at all.
#[must_use]
pub fn classify_show(stdout: Option<&str>) -> Poll {
    Poll::of_show(stdout)
}

/// Ask `systemctl` what the unit called `unit` is doing. Also how lososd
/// follows a backup or restore (`crate::backup`).
#[must_use]
pub fn poll_named(unit: &str) -> Poll {
    Poll::of_unit(unit)
}

/// The `nixos-rebuild` invocation the transient unit runs.
///
/// `--impure` is load-bearing, not a convenience: flake.nix reads
/// `modules/install-target.nix` and `modules/overrides.nix` from `/etc/nixos`
/// when it can, so a remote `losos.upgradeFlakeUri` keeps this box's drives,
/// firmware mode, unlock mode and settings. The nightly upgrade passes the
/// same flag (modules/updates.nix). Under the default local `flake_ref` both
/// files are in-tree and the flag changes nothing.
pub(crate) fn rebuild_command(flake_ref: &str) -> [&str; 5] {
    ["nixos-rebuild", "switch", "--flake", flake_ref, "--impure"]
}

/// The shipped [`Units`] for rebuilds: `losos-rebuild-<job>` running
/// [`rebuild_command`], its output appended to the rebuild log.
#[must_use]
pub fn rebuilds(paths: &Paths) -> Systemd {
    Systemd {
        prefix: UNIT_PREFIX.to_string(),
        description: "losos rebuild".to_string(),
        log: Some(paths.rebuild_log()),
        command: rebuild_command(&paths.flake_ref)
            .map(str::to_string)
            .to_vec(),
    }
}

/// The `systemd-run` arguments that start `job`'s transient unit.
///
/// `--setenv=PATH` with no value hands the unit lososd's own PATH:
/// systemd-run resolves `nixos-rebuild` against lososd's PATH
/// (modules/daemon.nix puts it there), and PID 1's compiled-in PATH holds
/// neither `nix` nor `git`.
#[must_use]
pub fn launch_args(paths: &Paths, job: &str) -> Vec<String> {
    rebuilds(paths).transient(job).args()
}

/// Record a terminal outcome for `job`, if it is still the tracked job.
///
/// A completion event for a job that a newer `change`/`apply`/`factory-reset`
/// has already superseded is dropped: otherwise a slow watcher could overwrite
/// the state of the rebuild that replaced it.
///
/// **The caller must hold the state lock.** This is a read-modify-write of
/// `state.json`, and running it unlocked is how a finishing rebuild used to
/// clobber the record of the one queued a moment earlier.
fn finish_locked(paths: &Paths, job: &str, st: RebuildState, progress: i64, message: String) {
    let mut state = read_state(&paths.state_file());
    match state.rebuild.as_mut() {
        Some(rb) if rb.job == job => {
            rb.state = st;
            rb.progress = progress;
            rb.message = message;
        }
        _ => {
            tracing::debug!(
                job,
                "outcome dropped: a newer rebuild has replaced this one"
            );
            return;
        }
    }
    tracing::info!(job, state = st.as_str(), "rebuild outcome recorded");
    if let Err(e) = write_state(&paths.state_file(), &state) {
        tracing::warn!(job, error = %e, "could not record rebuild outcome");
    }
}

/// Where a rebuild's outcome goes: `state.json`.
struct Rebuilds(IoLosos);

impl Record for Rebuilds {
    fn finished(&self, job: &str, end: End) {
        let (st, progress, message) = match end {
            End::Vanished => (
                RebuildState::Failed,
                0,
                "rebuild unit vanished (reboot or manual stop mid-rebuild) — system state unknown; apply again to retry".to_string(),
            ),
            End::Exited(code) => unit_outcome(code, &log_tail(&self.0.paths.rebuild_log())),
        };
        let _guard = self.0.lock_state();
        finish_locked(&self.0.paths, job, st, progress, message);
    }

    /// Runs inside the state lock in production, which is not reentrant.
    fn launch_failed(&self, job: &str, detail: &str) {
        finish_locked(
            &self.0.paths,
            job,
            RebuildState::Failed,
            0,
            format!("failed to start rebuild: {detail}"),
        );
    }

    fn in_flight(&self) -> Option<String> {
        let rb = read_state(&self.0.paths.state_file()).rebuild?;
        if rb.state != RebuildState::Building {
            return None;
        }
        tracing::info!(job = %rb.job, "re-attaching to in-flight rebuild");
        Some(rb.job)
    }
}

/// Watch a transient unit to completion and record the result. Blocking: call
/// it on its own thread.
pub fn watch_unit(backend: &IoLosos, job: &str, units: &mut dyn Units) {
    Watch::run(job, units, &Rebuilds(backend.clone()));
}

/// Start a rebuild for `job` and watch it in the background.
///
/// If `systemd-run` cannot be started at all, the tracked rebuild is flipped
/// straight to failed; otherwise the UI would sit at "building" forever with
/// no watcher on the way.
pub(crate) fn spawn_rebuild(backend: &IoLosos, job: &str) -> anyhow::Result<()> {
    // The handle is dropped, which detaches the watcher: it outlives the
    // command that queued the rebuild by design.
    spawn_rebuild_with(backend, job, rebuilds(&backend.paths)).map(|_| ())
}

/// [`spawn_rebuild`] over an explicit [`Units`]. Returns the watcher's
/// handle, so a caller that wants the outcome can join it.
///
/// # Errors
/// When the watcher thread cannot be started.
pub fn spawn_rebuild_with<U: Units>(
    backend: &IoLosos,
    job: &str,
    units: U,
) -> anyhow::Result<JoinHandle<()>> {
    Watch::spawn(job, units, Rebuilds(backend.clone()))
        .map_err(|detail| anyhow::anyhow!("failed to start rebuild: {detail}"))
}

/// Re-attach a watcher to an in-flight rebuild at daemon startup.
///
/// Load-bearing: `nixos-rebuild switch` restarts `lososd` during activation,
/// killing the watcher thread that started the rebuild. Without this, a state
/// file that says `building` would stay that way forever and the admin UI
/// would spin indefinitely.
pub fn start_supervisor(backend: &IoLosos) {
    // Detached on purpose: the daemon's job here is to get a watcher running,
    // not to wait for the rebuild.
    let _ = start_supervisor_with(backend, rebuilds(&backend.paths));
}

/// [`start_supervisor`] over an explicit [`Units`]. `None` means the state
/// file recorded no rebuild in flight, so nothing was spawned.
pub fn start_supervisor_with<U: Units>(backend: &IoLosos, units: U) -> Option<JoinHandle<()>> {
    Watch::reattach(units, Rebuilds(backend.clone()))
}

#[cfg(test)]
mod tests;
