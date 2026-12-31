//! The settings of a new box, asked from the edge that booted it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use losos_gateway_core::installs::{Lease, Script};
use losos_installer_core::mesh::{MeshNote, Refusal};

use crate::autoprovision::StagePath;
use crate::installer_io::log_line;
use crate::io_backend::atomic_write;
use crate::mesh_sign::Seal;
use crate::overrides::Overrides;

/// The address the edge wrote into this PC's boot.
pub struct LeaseAt(String);

/// How the asking ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The settings: the PC installs with them.
    Settings(Box<Lease>),
    /// The PC is to start from its own disk.
    OwnDisk,
}

/// One answer of the edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Reply {
    Settings(Box<Lease>),
    /// An admin has to accept the PC first.
    Wait,
    OwnDisk,
    /// No answer yet, or none that makes sense: ask again.
    Again(String),
}

/// How long the installer goes on asking, in seconds.
enum Patience {
    /// An admin who sits at the page has this long to press Accept. After
    /// that the PC starts its own system.
    Admin = 2 * 60,
    /// A network that comes up slowly.
    Edge = 10 * 60,
    Pause = 5,
}

impl Reply {
    /// Read curl's output: the body, then the status on a line of its own.
    pub(super) fn read(said: &str) -> Self {
        let (body, status) = said.rsplit_once('\n').unwrap_or(("", said));
        match status.trim() {
            "200" => match serde_json::from_str(body) {
                Ok(lease) => Self::Settings(Box::new(lease)),
                Err(error) => Self::Again(format!("its answer makes no sense: {error}")),
            },
            "202" => Self::Wait,
            "403" | "404" => Self::OwnDisk,
            other => Self::Again(format!("HTTP {other}")),
        }
    }
}

impl LeaseAt {
    /// The address given by hand, else the one on the kernel's command line.
    #[must_use]
    pub fn find(given: Option<&str>) -> Option<Self> {
        if let Some(given) = given {
            return Some(Self(given.to_string()));
        }
        let cmdline = std::fs::read_to_string("/proc/cmdline").ok()?;
        Script::lease_in(&cmdline).map(|address| Self(address.to_string()))
    }

    fn ask(&self, used: bool) -> Reply {
        let asked = Command::new("curl")
            .args(["-sS", "--max-time", "20", "--proto", "=http"])
            .args(["-w", "\n%{http_code}", "--url"])
            .arg(format!("{}?used={used}", self.0))
            .output();
        match asked {
            Ok(out) if out.status.success() => Reply::read(&String::from_utf8_lossy(&out.stdout)),
            Ok(out) => Reply::Again(String::from_utf8_lossy(&out.stderr).trim().to_string()),
            Err(error) => Reply::Again(format!("curl: {error}")),
        }
    }

    /// Ask until there is an answer, calling `waiting` once when an admin has
    /// to accept this PC.
    ///
    /// # Errors
    /// The edge gave no answer for ten minutes.
    pub fn settle(&self, used: bool, waiting: impl FnOnce()) -> anyhow::Result<Outcome> {
        log_line(&MeshNote::Asking(self.server()).to_string());
        let start = Instant::now();
        let mut waiting = Some(waiting);
        let mut waits_since = None;
        loop {
            match self.ask(used) {
                Reply::Settings(lease) => return Ok(Outcome::Settings(lease)),
                Reply::OwnDisk => return Ok(Outcome::OwnDisk),
                Reply::Wait => {
                    if let Some(tell) = waiting.take() {
                        log_line(&MeshNote::Waiting.to_string());
                        tell();
                    }
                    let since = waits_since.get_or_insert_with(Instant::now);
                    if since.elapsed() >= Duration::from_secs(Patience::Admin as u64) {
                        return Ok(Outcome::OwnDisk);
                    }
                }
                Reply::Again(why) => {
                    if start.elapsed() >= Duration::from_secs(Patience::Edge as u64) {
                        return Err(Self::refused(&Refusal::Unreachable(&why)));
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(Patience::Pause as u64));
        }
    }

    /// The edge's address without the random part, for the console.
    fn server(&self) -> &str {
        let rest = self.0.trim_start_matches("http://");
        rest.split('/').next().unwrap_or(rest)
    }

    fn refused(refusal: &Refusal) -> anyhow::Error {
        anyhow::Error::msg(refusal.to_string())
    }

    /// Check the settings as a box checks an Apply, and stage them for the
    /// install plan. They must be signed by a key in `trusted` when the
    /// medium names any, else by the key they came with.
    /// # Errors
    /// Says why the settings were refused.
    pub fn stage(lease: &Lease, trusted: &[String], stage: &Path) -> anyhow::Result<PathBuf> {
        let own = [lease.key().clone()];
        let trusted = if trusted.is_empty() { &own } else { trusted };
        let text = lease.overrides();
        let signed = Seal::verify(Some(lease.seal()), text, trusted)
            .map_err(|fault| Self::refused(&Refusal::BadSeal(&fault.to_string())))?;
        let note = MeshNote::Signed {
            signer: signed.box_name(),
            key: signed.key(),
        };
        log_line(&note.to_string());
        Overrides::new(text)
            .check_apply()
            .map_err(|why| Self::refused(&Refusal::FailsApply(why)))?;
        std::fs::create_dir_all(stage)?;
        let file = stage.join(StagePath::Overrides.as_str());
        atomic_write(&file, text.as_bytes())?;
        Ok(stage.to_path_buf())
    }
}
