//! An ask's prompts and what its answer does, over the live state, rooms
//! and messages. The rules are `losos_ai_core::tag::{prompts, handoff}`'s.

use losos_ai_core::tag::handoff::{Answered, RoomTalk};
use losos_ai_core::tag::prompts::{MadeFrom, Prompts};

use super::queue::{Fresh, Job};
use super::{Tag, Visibility};

impl Tag {
    /// What the ask gives the box's model, and what the mesh's head.
    pub(super) fn prompts(&self, job: &Job, system: &str, clearance: Visibility) -> Prompts {
        let (state, heard) = (self.state(), self.events().ring());
        let talk = RoomTalk::new(&state, &heard);
        Prompts::of(&talk, job, system, clearance)
    }

    /// Keep an answer among the room's messages, then hand the turn on, with
    /// what the answer was made from.
    pub(crate) fn answered(&self, job: &Job, answer: &str, made_from: MadeFrom) {
        let answered = Answered::build()
            .job(job)
            .answer(answer)
            .made_from(made_from)
            .done();
        let state = self.state();
        let Some(event) = answered.event(&state) else {
            return;
        };
        self.events().remember(event);
        let now_ms = Fresh::now_ms();
        let follow = answered.handed_on(&state, &self.rooms().members(), now_ms, Fresh::stamp);
        if let Some(follow) = follow {
            let _ = self.enqueue(follow);
        }
    }
}
