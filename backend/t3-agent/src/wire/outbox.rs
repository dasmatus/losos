//! What still has to be sent, in its order.

use std::collections::VecDeque;

use losos_t3_core::{Broken, FilePath, Frame, Limit};

use crate::files::{Sending, Sync};

enum Item {
    Frame(Frame),
    /// A changed path, read only when its turn comes, and whether the other
    /// end asked for all of it.
    Path(FilePath, bool),
}

/// The queue to the other end. Files keep their place in it, so whatever is
/// behind them arrives behind them.
#[derive(Default)]
pub(crate) struct Outbox {
    urgent: VecDeque<Frame>,
    items: VecDeque<Item>,
    sending: Option<Sending>,
    /// What the other end asked for since this was last empty.
    asked: usize,
}

impl Outbox {
    pub(crate) fn is_empty(&self) -> bool {
        self.urgent.is_empty() && self.items.is_empty() && self.sending.is_none()
    }

    pub(crate) fn push(&mut self, frame: Frame) {
        self.items.push_back(Item::Frame(frame));
    }

    /// Ahead of everything else. Only for frames that say nothing of files.
    pub(crate) fn push_first(&mut self, frame: Frame) {
        self.urgent.push_back(frame);
    }

    pub(crate) fn push_path(&mut self, path: FilePath, whole: bool) {
        self.items.push_back(Item::Path(path, whole));
    }

    /// Note that the other end asked for something that names `length` bytes.
    ///
    /// # Errors
    /// It keeps asking and takes no answer.
    pub(crate) fn asked(&mut self, length: usize) -> Result<(), Broken> {
        self.asked = if self.is_empty() { 0 } else { self.asked } + length + 256;
        if self.asked > Limit::Asked.bytes() {
            return Err(Broken::TooMuch);
        }
        Ok(())
    }

    /// The next frame. Nothing when the changes left turn out to be none.
    ///
    /// # Errors
    /// A changed file cannot be read.
    pub(crate) fn next(&mut self, sync: &mut Sync) -> anyhow::Result<Option<Frame>> {
        if let Some(frame) = self.urgent.pop_front() {
            return Ok(Some(frame));
        }
        loop {
            let begun = match self.sending.take() {
                Some(sending) => sending.next(sync)?,
                None => match self.items.pop_front() {
                    None => return Ok(None),
                    Some(Item::Frame(frame)) => return Ok(Some(frame)),
                    Some(Item::Path(path, whole)) => sync.send(&path, whole)?,
                },
            };
            if let Some((frame, rest)) = begun {
                self.sending = rest;
                return Ok(Some(frame));
            }
        }
    }
}
