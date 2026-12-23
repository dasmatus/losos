//! What a volume's writer asks of the boxes that hold its copies, and the
//! bytes both travel as: a JSON head, then the blocks.

use anyhow::{bail, ensure, Context as _};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::block::{Block, Size, Version};
use crate::record::Record;
use crate::state::{About, State};

/// One request to a box about its copies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "kebab-case")]
pub enum Request {
    /// The box itself: its name, its paired boxes, whether it takes copies.
    About,
    /// Every volume the box holds a copy of.
    List,
    /// The volume of this name, if the box holds a copy.
    Find { name: String },
    /// Hold a new, empty copy.
    Create { record: Record },
    /// Delete the copy; refused while another box writes the volume.
    Remove { volume: Holder },
    /// Whether this box was told to delete the volume with this id.
    Deleted { id: String },
    /// Take writes only from this epoch on, if the copy is still at `over`.
    Promise { volume: Holder, over: u32 },
    /// Still here; keeps the lease.
    Renew { volume: Holder },
    /// The writer unmounted; the lease ends now.
    Release { volume: Holder },
    /// Move the copy from one version to the next with the blocks sent.
    Commit {
        volume: Holder,
        from: Version,
        to: Version,
    },
    /// These blocks, with their stamps.
    Read { volume: Holder, blocks: Vec<u64> },
    /// The stamps past a place, in order, without data.
    Stamps {
        volume: Holder,
        after: (Version, u64),
    },
    /// Which of these blocks the copy never had written.
    Lacks { volume: Holder, blocks: Vec<u64> },
    /// Put blocks aside for a copy that is catching up. The first of a turn
    /// drops what an earlier one left, and ends it.
    Stage {
        volume: Holder,
        turn: u64,
        first: bool,
    },
    /// Take what the turn put aside, forget these blocks, stand at `to`.
    Adopt {
        volume: Holder,
        turn: u64,
        to: Version,
        forget: Vec<u64>,
    },
}

/// Who asks: the volume, the box writing it and the epoch it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holder {
    pub name: String,
    pub id: String,
    pub writer: String,
    pub epoch: u32,
}

/// A box's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "answer", rename_all = "kebab-case")]
pub enum Reply {
    About(About),
    Volumes {
        records: Vec<Record>,
    },
    Found {
        state: Option<State>,
    },
    /// Done; the version the copy stands at.
    Done {
        version: Version,
    },
    /// The copy stands elsewhere than the commit starts from.
    Behind {
        version: Version,
    },
    /// A newer epoch was promised to this writer.
    Fenced {
        epoch: u32,
        writer: String,
    },
    /// The blocks that follow.
    Blocks,
    /// The box holds no such copy.
    Missing,
    Refused {
        why: String,
    },
    /// The copy cannot be made: another volume has its name here.
    Taken,
}

/// A request or a reply with the blocks that go with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message<Head> {
    pub head: Head,
    pub blocks: Vec<Block>,
}

impl<Head> From<Head> for Message<Head> {
    fn from(head: Head) -> Self {
        Self {
            head,
            blocks: Vec::new(),
        }
    }
}

impl<Head: Serialize + DeserializeOwned> Message<Head> {
    /// # Errors
    /// Never in practice: every head is plain data.
    pub fn encode(&self) -> anyhow::Result<Vec<u8>> {
        let head = serde_json::to_vec(&self.head)?;
        let mut out = Vec::with_capacity(head.len() + self.blocks.len() * 64);
        out.extend_from_slice(&u32::try_from(head.len())?.to_le_bytes());
        out.extend_from_slice(&head);
        for block in &self.blocks {
            out.extend_from_slice(&block.index.to_le_bytes());
            out.extend_from_slice(&block.stamp.0.to_le_bytes());
            out.push(u8::from(!block.data.is_empty()));
            out.extend_from_slice(&block.data);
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
            blocks.push(Block {
                index: u64::from_le_bytes(*index),
                stamp: Version(i64::from_le_bytes(*stamp)),
                data: data.to_vec(),
            });
            rest = after;
        }
        Ok(Self { head, blocks })
    }
}

#[cfg(test)]
mod tests {
    use super::{Message, Request};
    use crate::block::{Block, Version};

    #[test]
    fn a_message_comes_back_whole_or_not_at_all() {
        let sent = Message {
            head: Request::Find { name: "db".into() },
            blocks: vec![
                Block::new(3, Version(9), vec![7; 4096]),
                Block::new(4, Version(9), Vec::new()),
            ],
        };
        let bytes = sent.encode().expect("encode");
        assert_eq!(Message::decode(&bytes).expect("decode"), sent);
        for cut in [0, 3, 10, bytes.len() - 1] {
            assert!(Message::<Request>::decode(&bytes[..cut]).is_err(), "{cut}");
        }
    }
}
