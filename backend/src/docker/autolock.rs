//! Docker's autolock, as [`Daemon`] asks for it: a manager's copy of the
//! Swarm (its services, secrets and certificate authority) is encrypted on
//! disk, and a restarted daemon stays locked until it is given the key.

use super::Daemon;
use anyhow::{bail, Context as _};
use serde_json::{json, Value};

/// What a locked engine said to a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlocking {
    /// The key fits; the engine is coming back into its Swarm.
    Opened,
    /// The key is not this Swarm's.
    WrongKey,
    /// The key fits, but the Swarm's managers could not reach this one, so
    /// Docker stopped its Swarm part. Only a restart starts it again.
    Stopped,
}

impl Daemon {
    /// The Swarm's spec with autolock set to `on`, or `None` when it
    /// already is.
    fn relocked(swarm: &Value, on: bool) -> Option<Value> {
        let mut spec = swarm["Spec"].clone();
        let was = spec["EncryptionConfig"]["AutoLockManagers"].as_bool() == Some(true);
        spec["EncryptionConfig"]["AutoLockManagers"] = json!(on);
        (was != on).then_some(spec)
    }

    /// Turn a manager's autolock on or off; `false` when it already was so.
    ///
    /// # Errors
    /// The engine refuses, as when another manager changes the Swarm too.
    pub fn set_autolock(&self, on: bool) -> anyhow::Result<bool> {
        let swarm = self.expect_ok("GET", "/swarm", None)?;
        let Some(spec) = Self::relocked(&swarm, on) else {
            return Ok(false);
        };
        let version = swarm["Version"]["Index"]
            .as_u64()
            .context("the Swarm has no version")?;
        let path = format!("/swarm/update?version={version}");
        self.expect_ok("POST", &path, Some(&spec))?;
        Ok(true)
    }

    /// The key that unlocks a manager of this Swarm; every manager has it.
    ///
    /// # Errors
    /// The engine refuses, or autolock is off.
    pub fn unlock_key(&self) -> anyhow::Result<String> {
        let answer = self.expect_ok("GET", "/swarm/unlockkey", None)?;
        answer["UnlockKey"]
            .as_str()
            .filter(|key| !key.is_empty())
            .map(str::to_owned)
            .context("the Swarm has no unlock key")
    }

    /// Give a locked engine its key.
    ///
    /// # Errors
    /// The engine refuses for any reason but a wrong key.
    pub fn unlock(&self, key: &str) -> anyhow::Result<Unlocking> {
        let body = json!({ "UnlockKey": key });
        let (status, answer) = self.call("POST", "/swarm/unlock", Some(&body))?;
        match status {
            200 => Ok(Unlocking::Opened),
            // 401: another Swarm's key. 400: not the shape of a key.
            400 | 401 => Ok(Unlocking::WrongKey),
            _ => {
                let said = answer["message"].as_str().unwrap_or_default();
                if said.contains("swarm component could not be started") {
                    return Ok(Unlocking::Stopped);
                }
                bail!("POST /swarm/unlock: {status}: {said}")
            }
        }
    }
}
