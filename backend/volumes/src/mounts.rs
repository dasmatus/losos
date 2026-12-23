//! The volumes mounted on this box, each with its writer, its disk and the
//! containers that use it.

use std::collections::{BTreeSet, HashMap};
use std::fs::Permissions;
use std::os::unix::fs::{chown, PermissionsExt as _};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::device::{Account, Device};
use crate::placing::Places;
use crate::record::Record;
use crate::relay::Relay;
use crate::writer::Writer;

/// One mounted volume.
pub(crate) struct Active {
    pub(crate) record: Record,
    pub(crate) writer: Arc<Writer<Relay>>,
    pub(crate) account: String,
    /// The containers using it, by Docker's id for each mount.
    pub(crate) users: BTreeSet<String>,
    pub(crate) device: Device,
    pub(crate) tending: JoinHandle<()>,
}

type Slot = Arc<Mutex<Option<Active>>>;

/// Every volume mounted here, and where things are.
pub struct Mounts {
    /// hivemind's socket for volumes.
    hive: PathBuf,
    /// Sockets and scratch files, gone after a reboot.
    pub(crate) run: PathBuf,
    /// The folder the volumes are mounted in.
    pub(crate) root: PathBuf,
    slots: Mutex<HashMap<String, Slot>>,
    /// Held while a device is picked and connected.
    pub(crate) picking: Mutex<()>,
    places: Mutex<Option<(Instant, Arc<Places>)>>,
}

impl Mounts {
    #[must_use]
    pub fn new(hive: PathBuf, run: PathBuf, root: PathBuf) -> Self {
        Self {
            hive,
            run,
            root,
            slots: Mutex::default(),
            picking: Mutex::default(),
            places: Mutex::default(),
        }
    }

    /// The boxes in reach, as of a few seconds ago at most: Docker asks
    /// several things in a row, and a box that is off takes time to tell.
    ///
    /// # Errors
    /// This box's hivemind does not answer.
    pub async fn places(&self) -> anyhow::Result<Arc<Places>> {
        let mut places = self.places.lock().await;
        if let Some((when, known)) = places.as_ref() {
            if when.elapsed() < Duration::from_secs(10) {
                return Ok(known.clone());
            }
        }
        let fresh = Arc::new(Places::look(&self.hive).await?);
        *places = Some((Instant::now(), fresh.clone()));
        Ok(fresh)
    }

    /// The folder of an account's volumes. Only its Docker may enter, so
    /// no other account reads what a container left open to everyone.
    ///
    /// # Errors
    /// The folder cannot be made or given to the account.
    pub fn admit(&self, account: &Account) -> anyhow::Result<()> {
        let folder = self.root.join(&account.name);
        std::fs::create_dir_all(&folder)?;
        std::fs::set_permissions(&folder, Permissions::from_mode(0o700))?;
        chown(&folder, Some(account.user), Some(account.group))?;
        Ok(())
    }

    /// Where the volume `name` is mounted: its account's folder, then what
    /// that account calls it.
    pub(crate) fn folder(&self, name: &str) -> PathBuf {
        let (account, own) = name.split_once('.').unwrap_or_default();
        self.root.join(account).join(own)
    }

    /// Where the volume called `name` is, or would be, seen by containers.
    #[must_use]
    pub fn path(&self, name: &str) -> PathBuf {
        self.folder(name).join("data")
    }

    pub(crate) async fn slot(&self, name: &str) -> Slot {
        self.slots
            .lock()
            .await
            .entry(name.to_string())
            .or_default()
            .clone()
    }

    pub(crate) async fn all(&self) -> Vec<Slot> {
        self.slots.lock().await.values().cloned().collect()
    }

    /// Mount the volume for one container, or share the mount it has here.
    /// Waits while another box's lease runs out.
    /// # Errors
    /// No such volume, another box has it, or too few copies.
    pub async fn mount(
        &self,
        account: &Account,
        name: &str,
        user: &str,
    ) -> anyhow::Result<PathBuf> {
        let slot = self.slot(name).await;
        let mut slot = slot.lock().await;
        if slot.as_ref().is_some_and(|active| active.writer.is_over()) {
            self.drop_lost(&mut slot).await;
        }
        if let Some(active) = slot.as_mut() {
            active.users.insert(user.to_string());
            return Ok(self.path(name));
        }
        let places = self.places().await?;
        let (record, _) = places.find(name).await?;
        let record = record.context("no such volume")?;
        let writer = Arc::new(Self::take_over(&places, &record).await?);
        let mut active = match self.attach(account, record, &writer).await {
            Ok(active) => active,
            Err(error) => {
                writer.release().await;
                return Err(error);
            }
        };
        active.users.insert(user.to_string());
        *slot = Some(active);
        tracing::info!("{name}: mounted for {}", account.name);
        Ok(self.path(name))
    }

    pub(crate) fn mounted_at(&self, active: &Active) -> PathBuf {
        self.folder(&active.record.name)
    }
}
