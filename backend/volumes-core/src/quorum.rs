//! What the one box writing a volume knows of its copies, and the reads and
//! writes it answers from them. Its caller lets one change happen at a time.

use super::block::Block;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use core::time::Duration;

use crate::block::{Size, Version};
use crate::lease::Claim;
use crate::link::Link;
use crate::message::{Reply, Request};
use crate::record::Record;
use crate::step::Step;

/// One copy as its writer sees it.
#[derive(losos_fields::Fields)]
#[fields(get, new)]
pub struct Slot<Port> {
    port: Arc<Port>,
    /// Whether the copy has every commit and takes the next one.
    in_step: Step,
}

/// What changes while a volume is mounted.
#[derive(losos_fields::Fields)]
#[fields(
    get(record, claim, slots, pending, over, turns, rooted),
    copy(version),
    set(version, pending),
    edit(dirty, over),
    build
)]
pub struct Quorum<Port> {
    record: Record,
    claim: Claim,
    slots: Vec<Slot<Port>>,
    /// The last commit a majority has.
    version: Version,
    /// The commit being sent, which some copies may have already.
    pending: Option<Version>,
    dirty: BTreeMap<u64, Vec<u8>>,
    /// Set once the volume is lost to another writer or given up.
    over: Arc<AtomicBool>,
    turns: AtomicU64,
    /// Set once the writer's own copy decides ([`Quorum::is_enough`]).
    rooted: Step,
}

/// The volume can no longer be read or written here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lost;

/// What a look at the copies in step came to.
#[derive(Debug, Default, losos_fields::Fields)]
#[fields(get, take(blocks))]
pub struct Found {
    /// The blocks asked for, `None` when no copy answered.
    blocks: Option<Vec<Vec<u8>>>,
    /// The boxes that were asked and did not answer.
    silent: Vec<String>,
}

impl<Port: Link> Quorum<Port> {
    /// The pause between two looks for a majority.
    #[must_use]
    pub fn pause() -> Duration {
        Duration::from_millis(500)
    }

    #[must_use]
    pub fn is_over(&self) -> bool {
        self.over.load(Ordering::Acquire)
    }

    #[must_use]
    pub fn in_step(&self) -> usize {
        self.slots.iter().filter(|slot| slot.in_step.get()).count()
    }

    /// Read from the first copy in step that answers, under what was
    /// written since the last flush.
    pub async fn look_up(&self, places: &[u64]) -> Found {
        if self.is_over() {
            return Found::default();
        }
        let mut silent = Vec::new();
        let missing = places
            .iter()
            .copied()
            .filter(|index| !self.dirty.contains_key(index));
        let missing: Vec<u64> = missing.collect();
        let mut found = missing.is_empty().then(Vec::new);
        for slot in self.slots.iter().filter(|slot| slot.in_step.get()) {
            if found.is_some() {
                break;
            }
            let asked = Request::Read {
                volume: self.claim.get(),
                blocks: missing.clone(),
            };
            match slot.port.ask_soon(asked).await {
                Ok(answer)
                    if *answer.head() == Reply::Blocks
                        && answer.blocks().len() == missing.len() =>
                {
                    found = Some(answer.into_blocks());
                }
                _ => silent.push(slot.port.box_name().to_string()),
            }
        }
        let blocks = found.map(|blocks| {
            let mut blocks = blocks.into_iter();
            places
                .iter()
                .map(|index| {
                    let dirty = self.dirty.get(index).cloned();
                    dirty.unwrap_or_else(|| blocks.next().map_or_else(Vec::new, Block::into_data))
                })
                .collect()
        });
        Found { blocks, silent }
    }

    /// The copies on these boxes missed something: they are out of step.
    pub fn set_out(&self, silent: &[String]) {
        for slot in &self.slots {
            if silent.iter().any(|name| name == slot.port.box_name()) {
                slot.in_step.set(false);
            }
        }
    }

    /// Take whole blocks in, and commit them when enough have gathered.
    ///
    /// # Errors
    /// [`Lost`] once another box writes the volume.
    pub async fn write(&mut self, blocks: Vec<(u64, Vec<u8>)>) -> Result<(), Lost> {
        if self.is_over() {
            return Err(Lost);
        }
        self.dirty.extend(blocks);
        if self.dirty.len() * Size::Block as usize >= Size::Batch as usize {
            self.commit().await?;
        }
        Ok(())
    }

    /// Commit what has gathered, if anything has.
    ///
    /// # Errors
    /// [`Lost`] once another box writes the volume.
    pub async fn flush(&mut self) -> Result<(), Lost> {
        if self.is_over() {
            return Err(Lost);
        }
        if self.dirty.is_empty() {
            return Ok(());
        }
        self.commit().await
    }
}
