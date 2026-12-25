//! Who may change the box, and when. Every command takes the state lock from
//! its first effect to its last, so two never interleave. The push to LosOS
//! Repos is the one long step that changes nothing here: a new box's first
//! copies the whole tree and takes minutes, so it runs with the lock free.

use super::IoLosos;
use crate::config_repo::{ConfigEnv, RepoConfig};
use crate::losos::{cmd_config, sync::Sync};
use std::sync::{MutexGuard, TryLockError};

impl IoLosos {
    /// Take the state lock. A poisoned one is taken all the same: it guards
    /// no memory, only the order of commands, and one panicked command must
    /// not stop every later one on a box with no shell.
    pub(crate) fn lock_state(&self) -> MutexGuard<'_, ()> {
        self.state_lock.lock().unwrap_or_else(|poisoned| {
            tracing::warn!("state lock was poisoned by a panicking command; recovering");
            poisoned.into_inner()
        })
    }

    /// Run one command with the state lock held throughout: a command reads,
    /// changes and writes in several calls, and two must not interleave.
    /// Not reentrant: never call it from inside `command`.
    /// # Errors
    /// When the command fails.
    pub fn serialized<T>(
        &self,
        command: impl FnOnce(&mut IoLosos) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let _guard = self.lock_state();
        let mut backend = self.clone();
        command(&mut backend)
    }

    /// One sync with LosOS Repos, and the History document. A push runs with
    /// the state lock free, one at a time: a sync that comes while one runs
    /// answers that the copy is being made.
    /// # Errors
    /// When the box's own state cannot be read or written.
    pub fn sync_config(&self) -> anyhow::Result<serde_json::Value> {
        self.sync_with(ConfigEnv::repo().as_ref())
    }

    fn sync_with(&self, repo: Option<&RepoConfig>) -> anyhow::Result<serde_json::Value> {
        let (sync, turn) = self.serialized(|appliance| {
            let sync = Sync::decide(appliance, repo)?;
            let turn = if sync.has_a_push() {
                self.push_turn()
            } else {
                None
            };
            Ok((sync, turn))
        })?;
        if sync.has_a_push() && turn.is_none() {
            return self.serialized(cmd_config);
        }
        let sync = sync.push(&mut self.clone());
        self.serialized(|appliance| sync.finish(appliance))
    }

    /// The right to push, or `None` while another push runs.
    fn push_turn(&self) -> Option<MutexGuard<'_, ()>> {
        match self.push_lock.try_lock() {
            Ok(turn) => Some(turn),
            Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }
}

#[cfg(test)]
mod tests;
