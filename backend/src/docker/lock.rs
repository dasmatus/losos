//! Keeps the mesh's Swarm locked at rest. A manager's Swarm gets Docker's
//! autolock, its key is sealed in the box's credential store, and a daemon
//! that comes back locked (a reboot, a crash, a rebuild) is unlocked with
//! it. Docker makes the key, so autolock is only left on once it is sealed.

use super::{Account, Daemon, Engine as _, LockState, Retry, Swarm, Unlocking};
use crate::credentials::{Credentials, Status};
use anyhow::Context as _;
use std::time::Duration;

/// The mesh daemon, the credential store, and the key sealed last.
pub struct SwarmLock {
    engine: Daemon,
    store: Credentials,
    sealed: Option<String>,
    /// The last pass had to turn autolock off again.
    refused: bool,
    retry: Retry,
}

impl SwarmLock {
    /// The credential modules/docker/lock.nix declares for the key.
    #[must_use]
    pub fn credential() -> &'static str {
        "swarm-unlock-key"
    }

    /// Set by modules/docker/lock.nix on a box that can run docker-mesh.
    fn switch_var() -> &'static str {
        "LOSOS_SWARM_LOCK"
    }

    /// The time to the next pass: short for a restarted manager, longer when
    /// each try would lock the Swarm for a moment with no key sealed.
    pub(crate) fn rest(&self) -> Duration {
        Duration::from_secs(if self.refused { 60 } else { 5 })
    }

    /// The lock of `engine`, its key kept in `store`, its tries in `retry`.
    #[must_use]
    pub fn new(engine: Daemon, store: Credentials, retry: Retry) -> Self {
        Self {
            engine,
            store,
            sealed: None,
            refused: false,
            retry,
        }
    }

    /// The mesh daemon's lock over the box's own store.
    #[must_use]
    pub fn of_mesh() -> Self {
        let store = crate::credentials::from_env();
        Self::new(Daemon::of(Account::Mesh), store, Retry::of_mesh())
    }

    /// Run passes on a thread of their own for the life of the daemon.
    pub fn start() {
        if std::env::var_os(Self::switch_var()).is_none() {
            return;
        }
        let spawned = std::thread::Builder::new()
            .name("lososd-swarm-lock".into())
            .spawn(|| Self::of_mesh().run());
        if let Err(e) = spawned {
            tracing::error!(error = ?e, "could not start the Swarm lock thread");
        }
    }

    fn run(mut self) {
        let mut last = String::new();
        loop {
            let said = match self.pass().and_then(|state| self.settle(state)) {
                Ok(state) => state.said().to_owned(),
                Err(e) => format!("the lock could not be kept: {e:#}"),
            };
            if said != last {
                tracing::info!("swarm lock: {said}");
                last = said;
            }
            std::thread::sleep(self.rest());
        }
    }

    /// One look at the daemon: unlock it, or see that it locks.
    ///
    /// # Errors
    /// The daemon does not answer, or the store does not seal or open.
    pub fn pass(&mut self) -> anyhow::Result<LockState> {
        self.refused = false;
        if Daemon::on_demand() && !self.engine.is_up() {
            // Nobody has started a Swarm here yet.
            return Ok(LockState::Nothing);
        }
        match self.engine.swarm()? {
            Swarm::Manager { .. } => self.keep(),
            swarm if swarm.is_locked() => self.open(),
            _ => Ok(LockState::Nothing),
        }
    }

    /// Turn autolock on and seal the key. When the key cannot be sealed,
    /// an autolock turned on just now goes off again: a locked Swarm whose
    /// key is nowhere would not outlive the next reboot.
    fn keep(&mut self) -> anyhow::Result<LockState> {
        let turned_on = self.engine.set_autolock(true)?;
        if let Err(e) = self.seal_key() {
            if turned_on {
                self.refused = true;
                self.engine
                    .set_autolock(false)
                    .context("the key is not sealed and autolock stayed on")?;
            }
            return Err(e);
        }
        Ok(LockState::Locked)
    }

    /// Seal the Swarm's key unless the store has that very one. The boot
    /// unit sets a file aside that did not open, so it is looked for too.
    fn seal_key(&mut self) -> anyhow::Result<()> {
        let key = self.engine.unlock_key()?;
        if self.sealed.is_none() {
            // One that does not open is replaced below.
            self.sealed = self.stored().unwrap_or_default();
        }
        let there = self.store.list()?.iter().any(Self::is_set);
        if !there || self.sealed.as_ref() != Some(&key) {
            self.store
                .put(Self::credential(), key.as_bytes())?
                .map_err(anyhow::Error::new)?;
            self.sealed = Some(key);
        }
        Ok(())
    }

    fn is_set(row: &Status) -> bool {
        row.name == Self::credential() && row.set
    }

    fn stored(&self) -> anyhow::Result<Option<String>> {
        let value = self.store.get(Self::credential())?;
        Ok(value.map(String::from_utf8).transpose()?)
    }

    /// Give a locked daemon the sealed key. A key that is there but does
    /// not open now is an error, not lost: the chip may answer next time.
    ///
    /// # Errors
    /// The store does not open the key, or the daemon does not answer.
    pub fn open(&self) -> anyhow::Result<LockState> {
        let Some(key) = self.stored()? else {
            return Ok(LockState::Lost);
        };
        if !self.retry.is_due() {
            return Ok(LockState::Waiting);
        }
        Ok(match self.engine.unlock(&key)? {
            Unlocking::Opened => {
                self.retry.clear();
                LockState::Opened
            }
            Unlocking::WrongKey => LockState::Lost,
            Unlocking::Stopped => LockState::Stopped,
        })
    }

    /// Restart a daemon that stopped its Swarm and count the try: this is
    /// how a promoted worker gets in later, after a longer wait each time.
    ///
    /// # Errors
    /// systemctl refuses.
    pub fn settle(&self, state: LockState) -> anyhow::Result<LockState> {
        if state == LockState::Stopped {
            // Without a count it waits less; without a restart it stays out.
            if let Err(error) = self.retry.count() {
                tracing::warn!("swarm: the restart could not be counted: {error}");
            }
            self.engine.restart_mesh()?;
        }
        Ok(state)
    }
}
