//! Bringing a copy back into step: its box was off, or missed a commit.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{bail, Context as _};

use crate::block::{Block, Size, Version};
use crate::link::Link;
use crate::message::{Holder, Message, Reply, Request};
use crate::writer::{Inner, Writer};

/// Copying what differs from a copy in step to one that is not. The
/// blocks wait aside there until they are all in, so the copy that is
/// catching up stays whole at its old version all the while.
struct Copying<Port> {
    source: Arc<Port>,
    target: Arc<Port>,
    volume: Holder,
    /// Blocks only the target has: written by a commit nobody else kept.
    forget: HashMap<u64, Version>,
    /// The source's version when the copying began.
    since: Version,
}

impl<Port: Link> Copying<Port> {
    async fn done(
        port: &Port,
        asked: impl Into<Message<Request>> + Send,
    ) -> anyhow::Result<Version> {
        match port.ask_soon(asked).await?.head {
            Reply::Done { version } => Ok(version),
            other => bail!("{}: {other:?}", port.box_name()),
        }
    }

    async fn blocks(port: &Port, asked: Request) -> anyhow::Result<Vec<Block>> {
        let answer = port.ask_soon(asked).await?;
        match answer.head {
            Reply::Blocks => Ok(answer.blocks),
            other => bail!("{}: {other:?}", port.box_name()),
        }
    }

    async fn stamps(&self, port: &Port, after: (Version, u64)) -> anyhow::Result<Vec<Block>> {
        let volume = self.volume.clone();
        Self::blocks(port, Request::Stamps { volume, after }).await
    }

    /// Copy all that differs now. The source goes on taking commits.
    async fn begin(source: Arc<Port>, target: Arc<Port>, volume: Holder) -> anyhow::Result<Self> {
        let renew = Request::Renew {
            volume: volume.clone(),
        };
        let since = Self::done(&source, renew).await?;
        let mut copying = Self {
            source,
            target,
            volume,
            forget: HashMap::new(),
            since,
        };
        let mut after = (Version::default(), 0);
        loop {
            let page = copying.stamps(&copying.target, after).await?;
            let Some(last) = page.last() else { break };
            after = (last.stamp, last.index);
            let held = page.iter().map(|block| (block.index, block.stamp));
            copying.forget.extend(held);
        }
        copying.stage(&[], true).await?;
        copying.copy_past((Version::default(), 0)).await?;
        Ok(copying)
    }

    async fn stage(&self, blocks: &[Block], first: bool) -> anyhow::Result<()> {
        let staged = Message {
            head: Request::Stage {
                volume: self.volume.clone(),
                first,
            },
            blocks: blocks.to_vec(),
        };
        Self::done(&self.target, staged).await.map(drop)
    }

    /// Put aside every block stamped past `after` that the target lacks.
    async fn copy_past(&mut self, mut after: (Version, u64)) -> anyhow::Result<()> {
        loop {
            let page = self.stamps(&self.source, after).await?;
            let Some(last) = page.last() else {
                return Ok(());
            };
            after = (last.stamp, last.index);
            let wanted: Vec<u64> = page
                .iter()
                .filter(|block| self.forget.remove(&block.index) != Some(block.stamp))
                .map(|block| block.index)
                .collect();
            for places in wanted.chunks(Size::Batch as usize / Size::Block as usize / 4) {
                let read = Request::Read {
                    volume: self.volume.clone(),
                    blocks: places.to_vec(),
                };
                let blocks = Self::blocks(&self.source, read).await?;
                self.stage(&blocks, false).await?;
            }
        }
    }

    /// Copy what changed since, while the writer holds still, and put the
    /// target in step with the source.
    async fn finish(mut self) -> anyhow::Result<()> {
        self.copy_past((self.since, u64::MAX)).await?;
        let renew = Request::Renew {
            volume: self.volume.clone(),
        };
        let adopt = Request::Adopt {
            to: Self::done(&self.source, renew).await?,
            forget: self.forget.into_keys().collect(),
            volume: self.volume,
        };
        Self::done(&self.target, adopt).await.map(drop)
    }
}

impl<Port: Link> Inner<Port> {
    /// Bring back every copy that can be, copying where one is behind.
    pub(crate) async fn rejoin_all(&mut self) {
        let all: Vec<usize> = (0..self.slots.len()).collect();
        for place in self.rejoin(&all).await {
            let caught = match self.copying(place) {
                Ok((source, target)) => {
                    let begun = Copying::begin(source, target, self.holder.clone()).await;
                    match begun {
                        Ok(copying) => copying.finish().await,
                        Err(error) => Err(error),
                    }
                }
                Err(error) => Err(error),
            };
            self.caught_up(place, &caught);
        }
    }

    fn copying(&self, place: usize) -> anyhow::Result<(Arc<Port>, Arc<Port>)> {
        let source = self.slots.iter().find(|slot| slot.in_step);
        let source = source.context("no copy in step to copy from")?;
        let target = self.slots.get(place).context("no such copy")?;
        Ok((source.port.clone(), target.port.clone()))
    }

    fn caught_up(&mut self, place: usize, caught: &anyhow::Result<()>) {
        let Some(slot) = self.slots.get_mut(place) else {
            return;
        };
        slot.in_step = caught.is_ok();
        let (volume, name) = (&self.record.name, slot.port.box_name());
        match caught {
            Ok(()) => tracing::info!("{volume}: the copy on {name} caught up"),
            Err(error) => tracing::warn!("{volume}: {name} did not catch up: {error:#}"),
        }
    }
}

impl<Port: Link> Writer<Port> {
    /// Bring the copy at `place` back while the volume stays in use; only
    /// the last few blocks are copied with the writer held still.
    pub(crate) async fn catch_up_beside(&self, place: usize) {
        let (ports, volume) = {
            let inner = self.inner.read().await;
            (inner.copying(place), inner.holder.clone())
        };
        let begun = match ports {
            Ok((source, target)) => Copying::begin(source, target, volume).await,
            Err(error) => Err(error),
        };
        let mut inner = self.inner.write().await;
        let caught = match begun {
            Ok(copying)
                if inner.slots.iter().any(|slot| {
                    slot.in_step && slot.port.box_name() == copying.source.box_name()
                }) =>
            {
                copying.finish().await
            }
            Ok(_) => Err(anyhow::anyhow!("the copy it came from went away")),
            Err(error) => Err(error),
        };
        inner.caught_up(place, &caught);
    }
}
