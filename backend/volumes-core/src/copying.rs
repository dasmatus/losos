//! Copying what differs from a copy in step to one that is not. The
//! blocks wait aside there until they are all in, so the copy that is
//! catching up stays whole at its old version all the while.

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cmp::Ordering;

use anyhow::bail;

use crate::block::{Block, Size, Version};
use crate::link::Link;
use crate::message::{Holder, Message, Reply, Request};
use crate::walk::Walk;

/// One copying, from its first block put aside to the last.
#[derive(losos_fields::Fields)]
#[fields(get(source))]
pub struct Copying<Port> {
    source: Arc<Port>,
    target: Arc<Port>,
    volume: Holder,
    /// Its number. The target drops what an earlier one put aside, and
    /// refuses the earlier one from then on.
    turn: u64,
    /// Blocks only the target has: written by a commit nobody else kept.
    forget: Vec<u64>,
    /// The source's version when the copying began.
    since: Version,
}

impl<Port: Link> Copying<Port> {
    /// Copy all that differs now. The source goes on taking commits.
    ///
    /// # Errors
    /// A box stops answering, refuses, or the volume was taken over.
    pub async fn begin(
        (source, target): (Arc<Port>, Arc<Port>),
        volume: Holder,
        turn: u64,
    ) -> anyhow::Result<Self> {
        let renew = Request::Renew {
            volume: volume.clone(),
        };
        let since = Self::done(&source, renew).await?;
        let mut copying = Self {
            source,
            target,
            volume,
            turn,
            forget: Vec::new(),
            since,
        };
        copying.stage(&[], true).await?;
        copying.compare().await?;
        Ok(copying)
    }

    async fn done(
        port: &Port,
        asked: impl Into<Message<Request>> + Send,
    ) -> anyhow::Result<Version> {
        match port.ask_soon(asked).await?.into_head() {
            Reply::Done { version } => Ok(version),
            other => bail!("{}: {other:?}", port.box_name()),
        }
    }

    async fn blocks(port: &Port, asked: Request) -> anyhow::Result<Vec<Block>> {
        let answer = port.ask_soon(asked).await?;
        match answer.head() {
            Reply::Blocks => Ok(answer.into_blocks()),
            other => bail!("{}: {other:?}", port.box_name()),
        }
    }

    /// How many blocks are asked for at once.
    fn batch() -> usize {
        Size::Batch as usize / Size::Block as usize / 4
    }

    /// Go through both copies' stamps side by side: a stamp only the source
    /// has is a block to copy. One only the target has is an old one of a
    /// block that is copied too, or a block to forget.
    async fn compare(&mut self) -> anyhow::Result<()> {
        let start = (Version::default(), 0);
        let mut ours = Walk::past(start, &self.source, &self.volume);
        let mut theirs = Walk::past(start, &self.target, &self.volume);
        let (mut wanted, mut extra) = (Vec::new(), Vec::new());
        loop {
            let order = match (ours.peek().await?, theirs.peek().await?) {
                (None, None) => break,
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (Some(our), Some(their)) => our.cmp(&their),
            };
            if order.is_le() {
                let place = ours.step();
                wanted.extend(place.filter(|_| order.is_lt()));
            }
            if order.is_ge() {
                let place = theirs.step();
                extra.extend(place.filter(|_| order.is_gt()));
            }
            if wanted.len() >= Self::batch() {
                self.copy(core::mem::take(&mut wanted)).await?;
            }
            if extra.len() >= Self::batch() {
                self.check(core::mem::take(&mut extra)).await?;
            }
        }
        self.copy(wanted).await?;
        self.check(extra).await
    }

    /// Put these blocks of the source aside at the target.
    async fn copy(&self, places: Vec<u64>) -> anyhow::Result<()> {
        if places.is_empty() {
            return Ok(());
        }
        let read = Request::Read {
            volume: self.volume.clone(),
            blocks: places,
        };
        let blocks = Self::blocks(&self.source, read).await?;
        self.stage(&blocks, false).await
    }

    /// Forget those of these blocks the source does not have at all. One it
    /// gets from now on is copied at the end, over the forgetting.
    async fn check(&mut self, places: Vec<u64>) -> anyhow::Result<()> {
        if places.is_empty() {
            return Ok(());
        }
        let lacks = Request::Lacks {
            volume: self.volume.clone(),
            blocks: places,
        };
        let lacking = Self::blocks(&self.source, lacks).await?;
        self.forget
            .extend(lacking.iter().map(super::block::Block::index));
        Ok(())
    }

    async fn stage(&self, blocks: &[Block], first: bool) -> anyhow::Result<()> {
        let staged = Message::new(
            Request::Stage {
                volume: self.volume.clone(),
                turn: self.turn,
                first,
            },
            blocks.to_vec(),
        );
        Self::done(&self.target, staged).await.map(drop)
    }

    /// Copy what changed since, while the writer holds still, and put the
    /// target in step with the source.
    ///
    /// # Errors
    /// A box stops answering, refuses, or the volume was taken over.
    pub async fn finish(self) -> anyhow::Result<()> {
        let mut changed = Walk::past((self.since, u64::MAX), &self.source, &self.volume);
        loop {
            let mut wanted = Vec::new();
            while wanted.len() < Self::batch() && changed.peek().await?.is_some() {
                wanted.extend(changed.step());
            }
            if wanted.is_empty() {
                break;
            }
            self.copy(wanted).await?;
        }
        let renew = Request::Renew {
            volume: self.volume.clone(),
        };
        let adopt = Request::Adopt {
            to: Self::done(&self.source, renew).await?,
            turn: self.turn,
            forget: self.forget,
            volume: self.volume,
        };
        Self::done(&self.target, adopt).await.map(drop)
    }
}
