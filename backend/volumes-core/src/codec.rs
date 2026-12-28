//! The bytes a message travels as: a JSON head, then the blocks.

use alloc::vec::Vec;

use anyhow::{bail, ensure, Context as _};
use serde::{de::DeserializeOwned, Serialize};

use crate::block::{Block, Size, Version};
use crate::message::Message;

impl<Head: Serialize + DeserializeOwned> Message<Head> {
    /// # Errors
    /// Never in practice: every head is plain data.
    pub fn encode(&self) -> anyhow::Result<Vec<u8>> {
        let head = serde_json::to_vec(self.head())?;
        let mut out = Vec::with_capacity(head.len() + self.blocks().len() * 64);
        out.extend_from_slice(&u32::try_from(head.len())?.to_le_bytes());
        out.extend_from_slice(&head);
        for block in self.blocks() {
            out.extend_from_slice(&block.index().to_le_bytes());
            out.extend_from_slice(&block.stamp().number().to_le_bytes());
            out.push(u8::from(!block.data().is_empty()));
            out.extend_from_slice(block.data());
        }
        Ok(out)
    }

    /// # Errors
    /// `bytes` is not one whole message.
    pub fn decode(bytes: &[u8]) -> anyhow::Result<Self> {
        let (len, rest) = bytes.split_first_chunk::<4>().context("no head")?;
        let len = usize::try_from(u32::from_le_bytes(*len))?;
        ensure!(rest.len() >= len, "a head cut short");
        let (head, mut rest) = rest.split_at(len);
        let head = serde_json::from_slice(head)?;
        let mut blocks = Vec::new();
        while !rest.is_empty() {
            let (index, after) = rest.split_first_chunk::<8>().context("no index")?;
            let (stamp, after) = after.split_first_chunk::<8>().context("no stamp")?;
            let (full, after) = after.split_first().context("no length")?;
            let len = match full {
                0 => 0,
                1 => Size::Block as usize,
                _ => bail!("a block of another size"),
            };
            ensure!(after.len() >= len, "a block cut short");
            let (data, after) = after.split_at(len);
            blocks.push(
                Block::build()
                    .index(u64::from_le_bytes(*index))
                    .stamp(Version::new(i64::from_le_bytes(*stamp)))
                    .data(data.to_vec())
                    .done(),
            );
            rest = after;
        }
        Ok(Self::new(head, blocks))
    }
}

#[cfg(test)]
mod tests;
