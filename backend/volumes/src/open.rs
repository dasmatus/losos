//! Taking a volume over: the promises a box needs before it writes.

use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Arc;

use anyhow::{bail, ensure};
use futures_util::future::join_all;
use tokio::sync::RwLock;

use crate::link::Link;
use crate::message::{Holder, Reply, Request};
use crate::record::Record;
use crate::state::State;
use crate::step::Step;
use crate::writer::{Inner, Slot, Writer};

impl<Port: Link> Writer<Port> {
    /// Become the volume's writer: a majority of its copies promise to
    /// take nothing older, and stand at the newest commit any of them has.
    /// # Errors
    /// Another box has it mounted, or no majority is in reach.
    pub async fn open(record: Record, me: &str, ports: Vec<Arc<Port>>) -> anyhow::Result<Self> {
        let over = Arc::new(AtomicBool::new(false));
        let slots = ports.into_iter().map(|port| Slot {
            port,
            in_step: Step::default(),
        });
        let mut inner = Inner {
            holder: Holder {
                name: record.name.clone(),
                id: record.id.clone(),
                writer: me.to_string(),
                epoch: 0,
            },
            slots: slots.collect(),
            version: crate::block::Version::default(),
            pending: None,
            dirty: std::collections::BTreeMap::new(),
            over: over.clone(),
            turns: AtomicU64::new(1),
            record,
        };
        inner.take_over().await?;
        let steps = inner.slots.iter();
        let steps = steps.map(|slot| (slot.port.box_name().to_string(), slot.in_step.clone()));
        Ok(Self {
            steps: steps.collect(),
            inner: RwLock::new(inner),
            over,
        })
    }
}

impl<Port: Link> Inner<Port> {
    async fn take_over(&mut self) -> anyhow::Result<()> {
        let (majority, all) = (self.record.majority(), self.slots.len());
        let states = join_all(self.slots.iter().map(|slot| self.look(&slot.port))).await;
        let there: Vec<&State> = states.iter().flatten().collect();
        let answered = there.len();
        ensure!(
            answered >= majority,
            "{answered} of {all} copies are in reach, {majority} are needed"
        );
        let writers = there.iter().filter_map(|state| state.writer.as_ref());
        if let Some(writer) = writers
            .into_iter()
            .find(|name| **name != self.holder.writer)
        {
            bail!("{writer} has it mounted");
        }
        let newest = there.iter().map(|state| state.epoch).max();
        self.holder.epoch = newest.unwrap_or_default() + 1;

        let volume = &self.holder;
        let promises = self.slots.iter().zip(&states).map(|(slot, state)| async {
            let over = state.as_ref()?.epoch;
            Self::promise(&slot.port, volume, over).await
        });
        let versions = join_all(promises).await;
        let given = versions.iter().flatten().count();
        ensure!(
            given >= majority,
            "{given} of {all} copies gave their promise, {majority} are needed"
        );
        self.version = versions.iter().flatten().max().copied().unwrap_or_default();
        for (slot, version) in self.slots.iter().zip(versions) {
            slot.in_step.set(version == Some(self.version));
        }
        if self.in_step() < majority {
            self.rejoin_all().await;
        }
        let ready = self.in_step();
        ensure!(ready >= majority, "{ready} of {all} copies caught up");
        // An empty commit marks the majority with the new epoch, so no
        // later writer picks up what an earlier one left on a lone copy.
        if self.commit().await.is_err() {
            bail!("another box took it");
        }
        Ok(())
    }

    /// The copy's version, once it promised itself to `volume`'s writer.
    pub(crate) async fn promise(
        port: &Port,
        volume: &Holder,
        over: u32,
    ) -> Option<crate::block::Version> {
        let volume = volume.clone();
        match port
            .ask_soon(Request::Promise { volume, over })
            .await
            .ok()?
            .head
        {
            Reply::Done { version } => Some(version),
            _ => None,
        }
    }
}
