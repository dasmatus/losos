//! Taking a volume over: the promises a box needs before it writes.

use alloc::string::ToString as _;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64};
use core::time::Duration;

use anyhow::{bail, ensure, Context as _};
use futures_util::future::join_all;

use crate::clock::Clock as _;
use crate::lease::Claim;
use crate::link::Link;
use crate::message::{Holder, Reply, Request};
use crate::quorum::{Quorum, Slot};
use crate::record::Record;
use crate::step::Step;

impl<Port: Link> Quorum<Port> {
    /// Become the volume's writer: a majority of its copies promise to
    /// take nothing older, and stand at the newest commit any of them has.
    /// # Errors
    /// Another box has it mounted, or no majority is in reach. The copies
    /// that gave their promise by then are free for the next one.
    pub async fn open(record: Record, me: &str, ports: Vec<Arc<Port>>) -> anyhow::Result<Self> {
        let slots = ports
            .into_iter()
            .map(|port| Slot::new(port, Step::default()));
        let mut quorum = Self::build()
            .claim(Claim::new(
                Holder::build()
                    .name(record.name().clone())
                    .id(record.id().clone())
                    .writer(me.to_string())
                    .epoch(0)
                    .done(),
            ))
            .slots(slots.collect())
            .version(crate::block::Version::default())
            .pending(None)
            .dirty(alloc::collections::BTreeMap::new())
            .over(Arc::new(AtomicBool::new(false)))
            .turns(AtomicU64::new(1))
            .rooted(Step::default())
            .record(record)
            .done();
        if let Err(error) = quorum.take_over().await {
            quorum.withdraw().await;
            return Err(error);
        }
        Ok(quorum)
    }

    async fn take_over(&mut self) -> anyhow::Result<()> {
        let (majority, all) = (self.record().majority(), self.slots().len());
        let holder = self.claim().get();
        let me = holder.writer();
        let states = join_all(self.slots().iter().map(|slot| self.look(slot.port()))).await;
        let answered = states.iter().flatten().count();
        ensure!(
            answered >= majority,
            "{answered} of {all} copies are in reach, {majority} are needed"
        );
        let there = self.trust(&states);
        let writers = there.iter().filter_map(|state| state.writer().as_ref());
        if let Some(writer) = writers.into_iter().find(|name| *name != me) {
            bail!("{writer} has it mounted");
        }
        let next = self.newest_epoch(&states, &there).checked_add(1);
        self.claim().raise(next.context("no epoch is left")?);

        let volume = &self.claim().get();
        let promises = self.slots().iter().zip(&states).map(|(slot, state)| async {
            let over = state.as_ref()?.epoch();
            Self::promise(slot.port(), volume, over).await
        });
        let versions = join_all(promises).await;
        let given = versions.iter().flatten().count();
        ensure!(
            given >= majority,
            "{given} of {all} copies gave their promise, {majority} are needed"
        );
        let decides = |slot: &Slot<Port>| !self.is_rooted() || self.is_home(slot);
        let slots = self.slots().iter().zip(&versions);
        let newest = slots
            .filter(|(slot, _)| decides(slot))
            .filter_map(|(_, version)| *version);
        let newest = newest.max();
        ensure!(newest.is_some(), "this box's own copy gave no promise");
        self.set_version(newest.unwrap_or_default());
        for (slot, version) in self.slots().iter().zip(versions) {
            slot.in_step().set(version == Some(self.version()));
        }
        if !self.is_enough() {
            self.rejoin_all().await;
        }
        let ready = self.in_step();
        ensure!(self.is_enough(), "{ready} of {all} copies caught up");
        // An empty commit marks the majority with the new epoch, so no
        // later writer picks up what an earlier one left on a lone copy.
        // Whoever opens it waits for this one, so it does not wait for ever.
        let marked = Port::Clock::within(Duration::from_secs(20), self.commit()).await;
        let marked = marked.context("too many boxes went out of reach")?;
        ensure!(marked.is_ok(), "another box took it");
        Ok(())
    }

    /// Give back every promise: no copy waits for a writer that never was.
    async fn withdraw(&self) {
        let volume = &self.claim().get();
        join_all(self.slots().iter().map(|slot| async {
            let volume = volume.clone();
            let _ = slot.port().ask_soon(Request::Release { volume }).await;
        }))
        .await;
    }

    /// The copy's version, once it promised itself to `volume`'s writer.
    pub async fn promise(port: &Port, volume: &Holder, over: u32) -> Option<crate::block::Version> {
        let volume = volume.clone();
        match port
            .ask_soon(Request::Promise { volume, over })
            .await
            .ok()?
            .into_head()
        {
            Reply::Done { version } => Some(version),
            _ => None,
        }
    }
}
