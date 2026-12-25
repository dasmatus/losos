//! What one copy does with a request from the box that writes it.

use std::time::{Duration, Instant};

use anyhow::{bail, ensure};

use crate::block::{Block, Version};
use crate::message::{Holder, Message, Reply, Request};
use crate::record::Record;
use crate::shelf::Held;
use crate::state::State;
use crate::store::Meta;

impl Request {
    /// The volume and the writer a request is about, if it names one.
    #[must_use]
    pub fn volume(&self) -> Option<&Holder> {
        match self {
            Self::About
            | Self::Deleted { .. }
            | Self::List
            | Self::Find { .. }
            | Self::Create { .. } => None,
            Self::Remove { volume }
            | Self::Promise { volume, .. }
            | Self::Renew { volume }
            | Self::Release { volume }
            | Self::Commit { volume, .. }
            | Self::Read { volume, .. }
            | Self::Stamps { volume, .. }
            | Self::Lacks { volume, .. }
            | Self::Stage { volume, .. }
            | Self::Adopt { volume, .. } => Some(volume),
        }
    }
}

impl Held {
    /// The volume, and the box that has it mounted. Blocks may still wait
    /// to be taken: a full disk must not keep the copy from being deleted.
    pub(crate) fn owner(&self, lease: Duration) -> anyhow::Result<(Record, Option<String>)> {
        let (record, writer) = self.store.owner()?;
        let leased = self.leased(lease) && !writer.is_empty();
        Ok((record, leased.then_some(writer)))
    }

    pub(crate) fn state(&mut self, lease: Duration) -> anyhow::Result<Option<State>> {
        if self.gone {
            return Ok(None);
        }
        self.store.be_whole()?;
        let Meta {
            record,
            version,
            epoch,
            writer,
        } = self.store.meta()?;
        let leased = self.leased(lease) && !writer.is_empty();
        Ok(Some(State {
            record,
            version,
            epoch,
            writer: leased.then(|| writer.clone()),
            promised: writer,
        }))
    }

    /// Whether the last writer still counts as there.
    pub(crate) fn leased(&self, lease: Duration) -> bool {
        self.heard.is_some_and(|heard| heard.elapsed() < lease)
    }

    pub(crate) fn act(
        &mut self,
        asked: &Request,
        blocks: &[Block],
        lease: Duration,
    ) -> anyhow::Result<Message<Reply>> {
        if self.gone {
            return Ok(Reply::Missing.into());
        }
        self.store.be_whole()?;
        let meta = self.store.meta()?;
        let Some(volume) = asked.volume().filter(|volume| volume.id == meta.record.id) else {
            return Ok(Reply::Missing.into());
        };
        if let Request::Promise { over, .. } = asked {
            return self.promise(&meta, volume, *over, lease).map(Message::from);
        }
        if (volume.epoch, &volume.writer) != (meta.epoch, &meta.writer) {
            return Ok(Self::fenced(&meta).into());
        }
        // A copy its writer let go of stays free, also when something the
        // writer asked before arrives late. Only a new promise takes it.
        if self.heard.is_some() {
            self.heard = Some(Instant::now());
        }
        let version = match asked {
            Request::Commit { from, to, .. } => {
                return self.commit(&meta, *from, *to, blocks).map(Message::from)
            }
            Request::Read { blocks: places, .. } => {
                return Ok(Self::these(self.store.read(places)?));
            }
            Request::Stamps { after, .. } => {
                return Ok(Self::these(self.store.stamps(*after)?));
            }
            Request::Lacks { blocks: places, .. } => {
                return Ok(Self::these(self.store.lacks(places)?));
            }
            Request::Release { .. } => {
                self.heard = None;
                meta.version
            }
            Request::Stage { turn, first, .. } => {
                if *first {
                    self.turn = Some(*turn);
                }
                self.in_turn(*turn)?;
                self.store.stage(*first, blocks)?;
                meta.version
            }
            Request::Adopt {
                turn, to, forget, ..
            } => {
                self.in_turn(*turn)?;
                // First: asked again after half of it, it would drop blocks.
                self.turn = None;
                self.store.adopt(*to, forget)?;
                *to
            }
            Request::Renew { .. } => meta.version,
            _ => bail!("not a request to one copy"),
        };
        Ok(Reply::Done { version }.into())
    }

    fn these(blocks: Vec<Block>) -> Message<Reply> {
        let head = Reply::Blocks;
        Message { head, blocks }
    }

    /// Two copyings to one copy would mix their blocks: only the one that
    /// began last goes on.
    fn in_turn(&self, turn: u64) -> anyhow::Result<()> {
        ensure!(self.turn == Some(turn), "another copying took its place");
        Ok(())
    }

    fn fenced(meta: &Meta) -> Reply {
        Reply::Fenced {
            epoch: meta.epoch,
            writer: meta.writer.clone(),
        }
    }

    /// Promise a newer epoch, only over the one the asker saw here, so two
    /// boxes that ask at once never both get a majority.
    fn promise(
        &mut self,
        meta: &Meta,
        volume: &Holder,
        over: u32,
        lease: Duration,
    ) -> anyhow::Result<Reply> {
        let taken = self.leased(lease) && !meta.writer.is_empty() && meta.writer != volume.writer;
        if taken || meta.epoch != over || volume.epoch <= meta.epoch {
            return Ok(Self::fenced(meta));
        }
        self.store.promise(volume.epoch, &volume.writer)?;
        self.heard = Some(Instant::now());
        Ok(Reply::Done {
            version: meta.version,
        })
    }

    /// A commit that is already here is done again without harm: its writer
    /// did not hear the first answer.
    fn commit(
        &mut self,
        meta: &Meta,
        from: Version,
        to: Version,
        blocks: &[Block],
    ) -> anyhow::Result<Reply> {
        if meta.version == to {
            return Ok(Reply::Done { version: to });
        }
        if meta.version != from {
            return Ok(Reply::Behind {
                version: meta.version,
            });
        }
        if blocks.iter().any(|block| block.index >= meta.record.blocks) {
            bail!("a block past the volume's end");
        }
        self.store.commit(to, blocks)?;
        Ok(Reply::Done { version: to })
    }
}
