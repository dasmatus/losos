//! Splitting the objects a box was asked for into frames of a fair size.

use alloc::string::String;
use alloc::vec::Vec;

use losos_hivemind::ObjectId;

use crate::frames::Frame;

/// The largest batch of objects one answer carries, in bytes.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Batch {
    Bytes = 8 * 1024 * 1024,
}

/// The frames of one answer, as its objects come in.
pub struct Batches {
    person: String,
    frames: Vec<Frame>,
    batch: Vec<(ObjectId, Vec<u8>)>,
    size: usize,
}

impl Batches {
    #[must_use]
    pub fn of(person: &str) -> Self {
        Self {
            person: person.into(),
            frames: Vec::new(),
            batch: Vec::new(),
            size: 0,
        }
    }

    fn end_batch(&mut self) {
        self.frames.push(Frame::Objects {
            person: self.person.clone(),
            objects: core::mem::take(&mut self.batch),
        });
        self.size = 0;
    }

    pub fn add(&mut self, id: ObjectId, sealed: Vec<u8>) {
        self.size += sealed.len();
        self.batch.push((id, sealed));
        if self.size >= Batch::Bytes as usize {
            self.end_batch();
        }
    }

    /// Every frame, the last one empty: it ends the answer, and ids that
    /// are missing here were in none.
    #[must_use]
    pub fn finish(mut self) -> Vec<Frame> {
        if !self.batch.is_empty() {
            self.end_batch();
        }
        self.end_batch();
        self.frames
    }
}

#[cfg(test)]
mod tests;
