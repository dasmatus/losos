//! Docker's autolock, as [`Daemon`] asks for it: a manager's copy of the
//! Swarm (its services, secrets and certificate authority) is encrypted on
//! disk, and a restarted daemon stays locked until it is given the key.

use super::{Daemon, Request, Unlocking};
use losos_docker_core::Reply;

impl Daemon {
    /// Turn a manager's autolock on or off; `false` when it already was so.
    ///
    /// # Errors
    /// The engine refuses, as when another manager changes the Swarm too.
    pub fn set_autolock(&self, on: bool) -> anyhow::Result<bool> {
        let swarm = self.ask(&Request::swarm())?;
        let Some(update) = Request::autolock(&swarm, on)? else {
            return Ok(false);
        };
        self.ask(&update)?;
        Ok(true)
    }

    /// The key that unlocks a manager of this Swarm; every manager has it.
    ///
    /// # Errors
    /// The engine refuses, or autolock is off.
    pub fn unlock_key(&self) -> anyhow::Result<String> {
        Ok(Reply::unlock_key(&self.ask(&Request::unlock_key())?)?)
    }

    /// Give a locked engine its key.
    ///
    /// # Errors
    /// The engine refuses for any reason but a wrong key.
    pub fn unlock(&self, key: &str) -> anyhow::Result<Unlocking> {
        Ok(self.reply(&Request::unlock(key))?.unlocking()?)
    }
}
