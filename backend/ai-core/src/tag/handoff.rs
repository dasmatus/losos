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
#[derive(Clone, Copy)]
pub struct RoomTalk<'a> {
    pub state: &'a State,
    pub heard: &'a Ring,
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
#[derive(Clone, Copy)]
pub struct Answered<'a> {
    pub job: &'a Job,
    pub answer: &'a str,
    pub made_from: MadeFrom,
}

impl Answered<'_> {
    /// The answer as a message of its room, when it came from one.
    #[must_use]
    pub fn event(&self, state: &State) -> Option<CacheEvent> {
        let slug = self
            .job
            .assistant
            .trim_start_matches(TagName::Prefix.text());
        let known = state.assistants.iter().find(|known| known.slug == slug);
        Some(CacheEvent {
            id: format!("answer-{}", self.job.id),
            room: self.job.room.clone()?,
            sender: format!("@{}", self.job.assistant),
            sender_name: known.map_or_else(|| slug.to_string(), |known| known.display.clone()),
            text: self.answer.to_string(),
        })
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
        let room = job.room.as_deref()?;
        if job.handoffs >= Most::Deep as u8 || Self::is_churning(state, room, now_ms) {
            return None;
        }
        let next = state
            .reached(self.answer, &[])
            .into_iter()
            .map(|assistant| TagName::matrix_localpart(&assistant.slug))
            .find(|next| *next != job.assistant && members.holds(room, next))?;
        Some(Job {
            room: job.room.clone(),
            rooms: job.rooms.clone(),
            handoffs: job.handoffs + 1,
            question_from: Some(self.made_from),
            ..Job::queued(stamp(), &job.person, &next, Origin::Mention, self.answer)
        })
    }

    /// Whether the room spent its handoffs for this minute, so two
    /// assistants cannot turn it into a waterfall.
    fn is_churning(state: &State, room: &str, now_ms: u64) -> bool {
        let since = now_ms.saturating_sub(60_000);
        state
            .jobs
            .iter()
            .filter(|job| job.handoffs > 0 && job.room.as_deref() == Some(room))
            .filter(|job| job.created_ms > since)
            .count()
            >= Most::PerRoomAMinute as usize
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;
    use serde_json::json;

    fn garden() -> (State, Members) {
        let mut state = State::seeded();
        state.assistants.push(Garden::gardener());
        let mut members = Members::default();
        let joined = json!({
            "state_key": "@tag-gardener:b", "content": { "membership": "join" },
        });
        members.seen("!a", &joined);
        (state, members)
    }

    fn handed_on(state: &State, members: &Members, handoffs: u8) -> Option<Job> {
        let mut job = Garden::ask(1, "tag-losos-tag", "what is the plan?");
        job.room = Some("!a".into());
        job.handoffs = handoffs;
        Answered {
            job: &job,
            answer: "ask @gardener",
            made_from: MadeFrom::Public,
        }
        .handed_on(state, members, 1_010_000, || Garden::stamp(9))
    }

    #[test]
    fn the_named_assistant_of_the_room_takes_the_next_turn() {
        let (state, members) = garden();
        let follow = handed_on(&state, &members, 0).unwrap();
        assert_eq!((follow.handoffs, &*follow.person), (1, "eva"));
        assert_eq!(follow.assistant, "tag-gardener");
        assert_eq!(follow.question, "ask @gardener");
        assert_eq!(follow.question_from, Some(MadeFrom::Public));
        // Three handoffs spent, or an assistant that is not in the room.
        assert_eq!(handed_on(&state, &members, 3), None);
        assert_eq!(handed_on(&state, &Members::default(), 0), None);
    }

    #[test]
    fn a_room_takes_two_handoffs_a_minute() {
        let (mut state, members) = garden();
        let follow = handed_on(&state, &members, 0).unwrap();
        state.jobs.push(follow.clone());
        assert!(handed_on(&state, &members, 0).is_some());
        state.jobs.push(follow);
        assert_eq!(handed_on(&state, &members, 0), None);
        state.jobs[0].created_ms = 950_000;
        assert!(handed_on(&state, &members, 0).is_some());
    }

    #[test]
    fn an_answer_is_heard_in_its_room_under_the_assistants_name() {
        let (state, _) = garden();
        let mut job = Garden::ask(1, "tag-gardener", "when?");
        let event = |job: &Job| {
            Answered {
                job,
                answer: "at noon",
                made_from: MadeFrom::Guarded,
            }
            .event(&state)
        };
        assert_eq!(event(&job), None);
        job.room = Some("!a".into());
        let heard = event(&job).unwrap();
        assert_eq!(
            (&*heard.sender, &*heard.sender_name),
            ("@tag-gardener", "Gardener")
        );
        assert_eq!(heard.id, format!("answer-{}", job.id));
    }
}
