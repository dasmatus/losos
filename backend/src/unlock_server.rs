//! Settings, Security, "Open the disk only at home": the Tang server the box
//! asks at every start, beside its TPM2, before the disk opens.
//!
//! `losos-disk-key` (`modules/disk-key.sh`) does the work on the disk. The
//! order is what keeps the owner in: the recovery code opens the disk and the
//! sealed key has been opened again before the setting is written, and the
//! TPM2 keeps its own key slot until a boot has gone through the server
//! (`modules/network-unlock.nix`).

pub use losos_state_core::unlock_server::UnlockServer;

use crate::backup::Busy;
use crate::losos::{commit_settings, queue_rebuild, Losos};
use crate::model::RebuildState;
use crate::options::Rejected;
use anyhow::Context;
use serde_json::{json, Value};

/// How the disk opens now, as `losos-disk-key status` prints it.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
pub struct Opening {
    /// The TPM2 alone opens the disk.
    chip: bool,
    /// This boot opened it through the Tang server.
    booted: bool,
}

/// What came of sealing the disk key to a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sealed {
    Done,
    /// No answer at the address, or not with the key named.
    NoServer,
}

/// The encrypted disk of one box.
pub trait Disk {
    /// Whether this box keeps its disk key in a TPM2 at all.
    fn has_chip(&self) -> bool;
    /// The Tang servers the installer was given, which no setting replaces.
    fn installed_servers(&self) -> Vec<String>;
    /// How the disk opens now.
    /// # Errors
    /// When the disk's header cannot be read.
    fn opening(&mut self) -> anyhow::Result<Opening>;
    /// Seal the disk key to the TPM2 and `server`, for the next rebuild.
    /// # Errors
    /// When the key could not be sealed and opened again.
    fn seal(&mut self, server: &UnlockServer) -> anyhow::Result<Sealed>;
}

/// The setting, as the pane reads it.
pub(crate) fn cmd_show<L: Losos>(l: &mut L, disk: &mut impl Disk) -> anyhow::Result<Value> {
    let server = UnlockServer::of(&l.read_overrides()?);
    let opening = disk.has_chip().then(|| disk.opening()).transpose()?;
    Ok(json!({
        "available": disk.has_chip(),
        "installed": disk.installed_servers(),
        "url": server.as_ref().map(UnlockServer::url),
        "thumbprint": server.as_ref().map(UnlockServer::thumbprint),
        "inUse": server.is_some() && opening.is_some_and(|now| now.booted && !now.chip),
    }))
}

/// Ask `server` at every start from the next one on.
pub(crate) fn cmd_set<L: Losos>(
    l: &mut L,
    disk: &mut impl Disk,
    server: &UnlockServer,
) -> anyhow::Result<Value> {
    may_change(l, disk)?;
    // `seal` makes it a passphrase of the disk, so there has to be one.
    l.recovery_code()?;
    if disk.seal(server)? == Sealed::NoServer {
        return Err(Rejected::new(format!(
            "no Tang server with that thumbprint answered at {}",
            server.url()
        ))
        .into());
    }
    write(l, Some(server))
}

/// Ask no server any more. The TPM2 gets its key slot back when the rebuilt
/// system starts `losos-chip-key` (`modules/unlock-server.nix`).
pub(crate) fn cmd_clear<L: Losos>(l: &mut L, disk: &mut impl Disk) -> anyhow::Result<Value> {
    may_change(l, disk)?;
    write(l, None)
}

fn may_change<L: Losos>(l: &mut L, disk: &impl Disk) -> anyhow::Result<()> {
    if !disk.has_chip() {
        return Err(Rejected::new("this box keeps no disk key in a TPM chip".into()).into());
    }
    if !disk.installed_servers().is_empty() {
        let why = "this box was installed with its own Tang server; only a reinstall changes that";
        return Err(Rejected::new(why.into()).into());
    }
    let state = l.load_state()?;
    if state.erase().is_some() {
        return Err(Busy::new("the box is being erased").into());
    }
    let building = |rebuild: &crate::model::Rebuild| rebuild.state() == RebuildState::Building;
    if state.rebuild().as_ref().is_some_and(building) {
        return Err(
            Busy::new("the box is still applying a change; try again when it is done").into(),
        );
    }
    Ok(())
}

fn write<L: Losos>(l: &mut L, server: Option<&UnlockServer>) -> anyhow::Result<Value> {
    let before = l.read_overrides()?;
    let body = UnlockServer::written(&before, server);
    l.write_overrides(&body)?;
    let commit = commit_settings(l, "Change", &before, &body);
    let job = queue_rebuild(l, "rebuild started")?;
    Ok(json!({ "job": job, "commit": commit }))
}

/// The disk of the box lososd runs on.
pub struct ThisDisk;

impl ThisDisk {
    /// Set by `modules/unlock-server.nix` on a box with a TPM2.
    fn tool() -> Option<String> {
        std::env::var("LOSOS_DISK_KEY")
            .ok()
            .filter(|t| !t.is_empty())
    }

    fn run(arguments: &[&str]) -> anyhow::Result<std::process::Output> {
        let tool = Self::tool().context("this box keeps no disk key in a TPM chip")?;
        std::process::Command::new(tool)
            .args(arguments)
            .stdin(std::process::Stdio::null())
            .output()
            .context("running losos-disk-key")
    }

    fn failed(what: &str, out: &std::process::Output) -> anyhow::Error {
        let why = String::from_utf8_lossy(&out.stderr);
        anyhow::anyhow!("losos-disk-key {what} ({}): {}", out.status, why.trim())
    }
}

impl Disk for ThisDisk {
    fn has_chip(&self) -> bool {
        Self::tool().is_some()
    }

    fn installed_servers(&self) -> Vec<String> {
        let servers = std::env::var("LOSOS_INSTALLED_TANG").unwrap_or_default();
        servers.split_whitespace().map(str::to_string).collect()
    }

    fn opening(&mut self) -> anyhow::Result<Opening> {
        let out = Self::run(&["status"])?;
        if !out.status.success() {
            return Err(Self::failed("status", &out));
        }
        serde_json::from_slice(&out.stdout).context("reading losos-disk-key's answer")
    }

    fn seal(&mut self, server: &UnlockServer) -> anyhow::Result<Sealed> {
        let out = Self::run(&["seal", server.url(), server.thumbprint()])?;
        match out.status.code() {
            Some(0) => Ok(Sealed::Done),
            Some(3) => Ok(Sealed::NoServer),
            _ => Err(Self::failed("seal", &out)),
        }
    }
}

#[cfg(test)]
mod tests;
