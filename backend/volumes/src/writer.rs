//! The one box writing a volume. Writes gather here until a flush sends
//! them to every copy in step; the flush returns once a majority has them
//! on disk. With no majority in reach, reads and writes wait for one.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::RwLock;

use crate::block::{Size, Version};
use crate::link::Link;
use crate::message::{Holder, Reply, Request};
use crate::record::Record;
use crate::step::Step;

/// One copy as its writer sees it.
pub(crate) struct Slot<Port> {
    pub(crate) port: Arc<Port>,
    /// Whether the copy has every commit and takes the next one.
    pub(crate) in_step: Step,
}

/// What changes while a volume is mounted.
pub(crate) struct Inner<Port> {
    pub(crate) record: Record,
    pub(crate) holder: Holder,
    pub(crate) slots: Vec<Slot<Port>>,
    /// The last commit a majority has.
    pub(crate) version: Version,
    /// The commit being sent, which some copies may have already.
    pub(crate) pending: Option<Version>,
    pub(crate) dirty: BTreeMap<u64, Vec<u8>>,
    pub(crate) over: Arc<AtomicBool>,
    pub(crate) turns: AtomicU64,
}

/// A mounted volume.
pub struct Writer<Port> {
    pub(crate) inner: RwLock<Inner<Port>>,
    /// Each copy's box and whether it is in step, to look at any time.
    pub(crate) steps: Vec<(String, Step)>,
    /// Set once the volume is lost to another writer or given up.
    pub(crate) over: Arc<AtomicBool>,
}

/// The volume can no longer be read or written here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lost;

impl<Port: Link> Inner<Port> {
    pub(crate) fn is_over(&self) -> bool {
        self.over.load(Ordering::Acquire)
    }

    pub(crate) fn in_step(&self) -> usize {
        self.slots.iter().filter(|slot| slot.in_step.get()).count()
    }
}

impl<Port: Link> Writer<Port> {
    /// The pause between two looks for a majority.
    pub(crate) fn pause() -> Duration {
        Duration::from_millis(500)
    }

    /// Stop waiting for copies: everything from now on fails.
    pub fn give_up(&self) {
        self.over.store(true, Ordering::Release);
    }

    /// Whether the volume was lost or given up.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.over.load(Ordering::Acquire)
    }

    /// The blocks at `places`, each whole or empty for zeros.
    ///
    /// # Errors
    /// [`Lost`] once another box writes the volume.
    pub async fn read(&self, places: &[u64]) -> Result<Vec<Vec<u8>>, Lost> {
        loop {
            if let Some(found) = self.try_read(places).await {
                return Ok(found);
            }
            let mut inner = self.inner.write().await;
            if inner.is_over() {
                return Err(Lost);
            }
            inner.rejoin_all().await;
            if inner.in_step() == 0 {
                drop(inner);
                tokio::time::sleep(Self::pause()).await;
            }
        }
    }

    /// Read from the first copy in step that answers. One that does not is
    /// out of step from then on; `None` when none did.
    async fn try_read(&self, places: &[u64]) -> Option<Vec<Vec<u8>>> {
        let mut silent = Vec::new();
        let inner = self.inner.read().await;
        if inner.is_over() {
            return None;
        }
        let missing = places
            .iter()
            .copied()
            .filter(|index| !inner.dirty.contains_key(index));
        let missing: Vec<u64> = missing.collect();
        let mut found = missing.is_empty().then(Vec::new);
        for slot in inner.slots.iter().filter(|slot| slot.in_step.get()) {
            if found.is_some() {
                break;
            }
            let asked = Request::Read {
                volume: inner.holder.clone(),
                blocks: missing.clone(),
            };
            match slot.port.ask_soon(asked).await {
                Ok(answer)
                    if answer.head == Reply::Blocks && answer.blocks.len() == missing.len() =>
                {
                    found = Some(answer.blocks);
                }
                _ => silent.push(slot.port.box_name().to_string()),
            }
        }
        let found = found.map(|blocks| {
            let mut blocks = blocks.into_iter();
            places
                .iter()
                .map(|index| {
                    let dirty = inner.dirty.get(index).cloned();
                    dirty.unwrap_or_else(|| blocks.next().map_or_else(Vec::new, |block| block.data))
                })
                .collect()
        });
        drop(inner);
        if !silent.is_empty() {
            let inner = self.inner.write().await;
            for slot in &inner.slots {
                if silent.iter().any(|name| name == slot.port.box_name()) {
                    slot.in_step.set(false);
                }
            }
        }
        found
    }

    /// Take whole blocks in; they reach the copies at the next flush, or
    /// now when enough have gathered.
    ///
    /// # Errors
    /// [`Lost`] once another box writes the volume.
    pub async fn write(&self, blocks: Vec<(u64, Vec<u8>)>) -> Result<(), Lost> {
        let mut inner = self.inner.write().await;
        if inner.is_over() {
            return Err(Lost);
        }
        inner.dirty.extend(blocks);
        if inner.dirty.len() * Size::Block as usize >= Size::Batch as usize {
            inner.commit().await?;
        }
        Ok(())
    }

    /// Return once a majority of the copies has every write so far.
    ///
    /// # Errors
    /// [`Lost`] once another box writes the volume.
    pub async fn flush(&self) -> Result<(), Lost> {
        let mut inner = self.inner.write().await;
        if inner.is_over() {
            return Err(Lost);
        }
        if inner.dirty.is_empty() {
            return Ok(());
        }
        inner.commit().await
    }

    /// Let another box write the volume from now on.
    pub async fn release(&self) {
        self.give_up();
        let inner = self.inner.read().await;
        let volume = inner.holder.clone();
        inner.tell(&Request::Release { volume }).await;
    }

    /// The boxes whose copies have every commit. Never waits for a flush.
    #[must_use]
    pub fn in_step(&self) -> Vec<String> {
        let steps = self.steps.iter().filter(|(_, step)| step.get());
        steps.map(|(name, _)| name.clone()).collect()
    }
}
