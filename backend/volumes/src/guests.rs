//! What other boxes may ask of this one's copies. Their questions go through
//! [`Guest`], so each reaches its own volumes and what paired boxes share.

use crate::message::{Message, Reply, Request};
use crate::scope::{Copies, Guest};
use crate::shelf::Shelf;

impl Shelf {
    /// Answer another box.
    #[must_use]
    pub fn answer_guest(&self, guest: &Guest, asked: Message<Request>) -> Message<Reply> {
        let (head, blocks) = asked.into_parts();
        match guest.enter(head, self) {
            Ok(head) => {
                let answer = self.answer(guest.name(), Message::new(head, blocks));
                let (head, blocks) = answer.into_parts();
                Message::new(guest.leave(head), blocks)
            }
            Err(answer) => Message::from(*answer),
        }
    }
}

impl Copies for Shelf {
    fn has(&self, name: &str) -> bool {
        self.file(name).exists()
    }

    fn is_sealed(&self, name: &str) -> bool {
        matches!(self.record(name), Ok(Some(record)) if record.sealed())
    }

    fn spare(&self) -> u64 {
        self.for_others()
    }
}
