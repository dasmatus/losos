//! Going through the stamps of a copy a page at a time, so a volume of any
//! size is compared in little memory.

use alloc::collections::VecDeque;
use alloc::sync::Arc;

use anyhow::bail;

use crate::block::{Block, Version};
use crate::link::Link;
use crate::message::{Holder, Reply, Request};

/// The stamps of one copy past a place, oldest first.
pub struct Walk<Port> {
    port: Arc<Port>,
    volume: Holder,
    after: (Version, u64),
    page: VecDeque<Block>,
    ended: bool,
}

impl<Port: Link> Walk<Port> {
    pub fn past(after: (Version, u64), port: &Arc<Port>, volume: &Holder) -> Self {
        Self {
            port: port.clone(),
            volume: volume.clone(),
            after,
            page: VecDeque::new(),
            ended: false,
        }
    }

    /// The next stamp and its block, left in place.
    ///
    /// # Errors
    /// The box does not answer, or answers something else.
    pub async fn peek(&mut self) -> anyhow::Result<Option<(Version, u64)>> {
        if self.page.is_empty() && !self.ended {
            let asked = Request::Stamps {
                volume: self.volume.clone(),
                after: self.after,
            };
            let answer = self.port.ask_soon(asked).await?;
            if *answer.head() != Reply::Blocks {
                bail!("{}: {:?}", self.port.box_name(), answer.head());
            }
            self.ended = answer.blocks().is_empty();
            self.page = answer.into_blocks().into();
        }
        Ok(self
            .page
            .front()
            .map(|block| (block.stamp(), block.index())))
    }

    /// Go past the stamp [`Walk::peek`] showed; the block it is of.
    pub fn step(&mut self) -> Option<u64> {
        let block = self.page.pop_front()?;
        self.after = (block.stamp(), block.index());
        Some(block.index())
    }
}
