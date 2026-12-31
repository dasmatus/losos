//! The boxes of this gateway's own network that share their storage, as each
//! of them tells the gateway (`POST /cluster/pool`). Every box gets the whole
//! list back and keeps copies for the others, sealed by the box they belong
//! to, so nobody types a pairing code. The gateway holds names, ports and
//! public keys; no data passes through it.

mod member;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ring::rand::{SecureRandom as _, SystemRandom};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::error::RegistryError;
use crate::fsutil;

pub use member::Member;

/// The list, in one file beside the registry.
#[derive(Debug)]
pub struct Pool {
    file: PathBuf,
    /// One change at a time.
    lock: Mutex<()>,
}

/// What a box gets back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listing {
    /// Which gateway's list this is: made once, the same for good.
    id: String,
    boxes: Vec<Member>,
}

/// The file.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Kept {
    id: String,
    /// By appliance id.
    boxes: BTreeMap<String, Seen>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Seen {
    #[serde(flatten)]
    member: Member,
    /// When the box last asked, to the day.
    seen: u64,
}

/// How long and how many.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Limit {
    Boxes = 64,
    Day = 86_400,
    /// A box that has not asked for this long is off the list.
    Silent = 30 * 86_400,
}

impl Pool {
    /// The list beside `registry`.
    #[must_use]
    pub fn beside(registry: &Path) -> Self {
        Self {
            file: registry.with_file_name("pool.json"),
            lock: Mutex::new(()),
        }
    }

    /// The ids on the list.
    ///
    /// # Errors
    /// The file cannot be read.
    pub async fn ids(&self) -> Result<Vec<String>, RegistryError> {
        Ok(self.read().await?.boxes.into_keys().collect())
    }

    /// Put `member` on the list as the box `id`, or with none take it off, and
    /// drop those in `gone`.
    ///
    /// # Errors
    /// Another box has that name or key, or the file fails.
    pub async fn list(
        &self,
        id: &str,
        member: Option<Member>,
        gone: &[String],
    ) -> Result<Listing, RegistryError> {
        let _guard = self.lock.lock().await;
        let mut kept = self.read().await?;
        let now = Self::now();
        let mut changed = kept.sweep(gone, now);
        if kept.id.is_empty() {
            kept.id = Self::fresh_id()?;
            changed = true;
        }
        changed |= match member {
            Some(member) => kept.take(id, member, now)?,
            None => kept.boxes.remove(id).is_some(),
        };
        if changed {
            let bytes = serde_json::to_vec_pretty(&kept)?;
            fsutil::atomic_write(&self.file, &bytes, 0o600).await?;
        }
        Ok(kept.told(id))
    }

    async fn read(&self) -> Result<Kept, RegistryError> {
        match tokio::fs::read(&self.file).await {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Kept::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn now() -> u64 {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        since.unwrap_or(Duration::ZERO).as_secs()
    }

    fn fresh_id() -> Result<String, RegistryError> {
        let mut bytes = [0_u8; 16];
        let filled = SystemRandom::new().fill(&mut bytes);
        filled.map_err(|_| std::io::Error::other("the system has no randomness"))?;
        Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
    }
}

impl Kept {
    /// Drop the boxes in `gone` and those silent for too long.
    fn sweep(&mut self, gone: &[String], now: u64) -> bool {
        let before = self.boxes.len();
        self.boxes.retain(|id, row| {
            !gone.contains(id) && now.saturating_sub(row.seen) < Limit::Silent as u64
        });
        self.boxes.len() != before
    }

    /// Whether the file changes with `member` as the box `id`.
    fn take(&mut self, id: &str, member: Member, now: u64) -> Result<bool, RegistryError> {
        let others = self.boxes.iter().filter(|(other, _)| *other != id);
        for (holder, row) in others {
            if row.member.clashes(&member) {
                return Err(RegistryError::HostnameTaken {
                    hostname: member.name().clone(),
                    holder: holder.clone(),
                });
            }
        }
        if let Some(row) = self.boxes.get(id) {
            if row.member == member && now.saturating_sub(row.seen) < Limit::Day as u64 {
                return Ok(false);
            }
        } else if self.boxes.len() as u64 >= Limit::Boxes as u64 {
            tracing::warn!("the storage pool is full: {id} is not on the list");
            return Ok(false);
        }
        let row = Seen { member, seen: now };
        self.boxes.insert(id.to_string(), row);
        Ok(true)
    }

    /// The list, for a box that is on it. Any other gets none: the boxes it
    /// would reach do not know it.
    fn told(self, id: &str) -> Listing {
        let on = self.boxes.contains_key(id);
        let boxes = self.boxes.into_values().map(|row| row.member);
        Listing {
            id: self.id,
            boxes: boxes.filter(|_| on).collect(),
        }
    }
}

#[cfg(test)]
mod tests;
