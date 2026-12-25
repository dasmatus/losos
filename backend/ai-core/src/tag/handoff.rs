//! What an assistant reads of its room before it answers, and what its
//! answer does there: the others can read it, and one it names by `@handle`
//! takes the next turn, up to a few turns deep.

use alloc::format;
use alloc::string::{String, ToString};

use losos_visibility::Visibility;

use super::job::{Job, Origin, Stamp};
use super::prompts::MadeFrom;
use super::ring::{CacheEvent, Ring, Speakers};
use super::rooms::Members;
use super::{State, TagName};

/// What keeps two assistants from tagging each other forever.
#[repr(u8)]
#[derive(Debug, Clone, Copy)]
enum Most {
    /// Handoffs one ask may chain; the last reply's own mentions are left
    /// alone.
    Deep = 3,
    /// Handoffs one room may take per minute.
    PerRoomAMinute = 2,
}

/// A room as an ask in it reads it.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct RoomTalk<'a> {
    state: &'a State,
    heard: &'a Ring,
}

impl RoomTalk<'_> {
    /// What the ask's own room said last in front of what its search found,
    /// unless the room is graded above the assistant's clearance.
    #[must_use]
    pub fn with(
        &self,
        room: Option<&str>,
        clearance: Visibility,
        speakers: Speakers,
        found: String,
    ) -> String {
        let talk = room
            .filter(|room| State::allowed(clearance, self.state.area_of("chat", room)))
            .map_or_default(|room| self.heard.talk(room, speakers));
        if talk.is_empty() {
            return found;
        }
        format!("The room's last messages, oldest first:\n{talk}\n\n{found}")
    }
}

/// An ask that was answered.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Answered<'a> {
    job: &'a Job,
    answer: &'a str,
    made_from: MadeFrom,
}

impl Answered<'_> {
    /// The answer as a message of its room, when it came from one.
    #[must_use]
    pub fn event(&self, state: &State) -> Option<CacheEvent> {
        let slug = self
            .job
            .assistant()
            .trim_start_matches(TagName::Prefix.text());
        let known = state
            .assistants()
            .iter()
            .find(|known| *known.slug() == slug);
        Some(
            CacheEvent::build()
                .id(format!("answer-{}", self.job.id()))
                .room(self.job.room().clone()?)
                .sender(format!("@{}", self.job.assistant()))
                .sender_name(
                    known.map_or_else(|| slug.to_string(), |known| known.display().clone()),
                )
                .text(self.answer.to_string())
                .done(),
        )
    }

    /// The ask that the answer hands to the first other assistant of the
    /// room it names. `now_ms` is unix ms; `stamp` draws the new ask's id.
    pub fn handed_on(
        &self,
        state: &State,
        members: &Members,
        now_ms: u64,
        stamp: impl FnOnce() -> Stamp,
    ) -> Option<Job> {
        let job = self.job;
        let room = job.room().as_deref()?;
        if job.handoffs() >= Most::Deep as u8 || Self::is_churning(state, room, now_ms) {
            return None;
        }
        let next = state
            .reached(self.answer, &[])
            .into_iter()
            .map(|assistant| TagName::matrix_localpart(assistant.slug()))
            .find(|next| *next != *job.assistant() && members.holds(room, next))?;
        Some(
            Job::queued(stamp(), job.person(), &next, Origin::Mention, self.answer)
                .with_room(job.room().clone())
                .with_rooms(job.rooms().clone())
                .with_handoffs(job.handoffs() + 1)
                .with_question_from(Some(self.made_from)),
        )
    }

    /// Whether the room spent its handoffs for this minute, so two
    /// assistants cannot turn it into a waterfall.
    fn is_churning(state: &State, room: &str, now_ms: u64) -> bool {
        let since = now_ms.saturating_sub(60_000);
        state
            .jobs()
            .iter()
            .filter(|job| job.handoffs() > 0 && job.room().as_deref() == Some(room))
            .filter(|job| job.created_ms() > since)
            .count()
            >= Most::PerRoomAMinute as usize
    }
}

#[cfg(test)]
mod tests;
