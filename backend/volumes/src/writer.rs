//! The one box writing a volume. Writes gather here until a flush sends
//! them to every copy in step; the flush returns once a majority has them
//! on disk. With no majority in reach, reads and writes wait for one. This
//! holds the lock; [`Quorum`] decides what happens under it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use losos_volumes_core::clock::Clock as _;
use losos_volumes_core::lease::Claim;
use losos_volumes_core::quorum::Quorum;
use losos_volumes_core::step::Step;
use tokio::sync::RwLock;

pub use losos_volumes_core::quorum::Lost;

use crate::link::Link;
use crate::record::Record;

/// A mounted volume.
#[derive(losos_fields::Fields)]
#[fields(get(inner, steps, claim, ports), build)]
pub struct Writer<Port> {
    inner: RwLock<Quorum<Port>>,
    /// Each copy's box and whether it is in step, to look at any time.
    steps: Vec<(String, Step)>,
    /// What keeping the lease needs, with no wait for `inner`.
    claim: Claim,
    ports: Vec<Arc<Port>>,
    /// Set once the volume is lost to another writer or given up.
    over: Arc<AtomicBool>,
}

impl<Port: Link> Writer<Port> {
    /// Become the volume's writer ([`Quorum::open`]).
    ///
    /// # Errors
    /// Another box has it mounted, or no majority is in reach.
    pub async fn open(record: Record, me: &str, ports: Vec<Arc<Port>>) -> anyhow::Result<Self> {
        let inner = Quorum::open(record, me, ports).await?;
        let ports = inner.slots().iter().map(|slot| slot.port().clone());
        let steps = inner.slots().iter();
        let steps = steps.map(|slot| (slot.port().box_name().to_string(), slot.in_step().clone()));
        Ok(Self {
            steps: steps.collect(),
            claim: inner.claim().clone(),
            ports: ports.collect(),
            over: inner.over().clone(),
            inner: RwLock::new(inner),
        })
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
                Port::Clock::rest(Quorum::<Port>::pause()).await;
            }
        }
    }

    /// Read from the first copy in step that answers. One that does not is
    /// out of step from then on; `None` when none did.
    async fn try_read(&self, places: &[u64]) -> Option<Vec<Vec<u8>>> {
        let found = self.inner.read().await.look_up(places).await;
        if !found.silent().is_empty() {
            self.inner.write().await.set_out(found.silent());
        }
        found.into_blocks()
    }

    /// Take whole blocks in; they reach the copies at the next flush, or
    /// now when enough have gathered.
    ///
    /// # Errors
    /// [`Lost`] once another box writes the volume.
    pub async fn write(&self, blocks: Vec<(u64, Vec<u8>)>) -> Result<(), Lost> {
        self.inner.write().await.write(blocks).await
    }

    /// Return once a majority of the copies has every write so far.
    ///
    /// # Errors
    /// [`Lost`] once another box writes the volume.
    pub async fn flush(&self) -> Result<(), Lost> {
        self.inner.write().await.flush().await
    }

    /// The boxes whose copies have every commit. Never waits for a flush.
    #[must_use]
    pub fn in_step(&self) -> Vec<String> {
        let steps = self.steps.iter().filter(|(_, step)| step.get());
        steps.map(|(name, _)| name.clone()).collect()
    }
}
