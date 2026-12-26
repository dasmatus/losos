//! What an assistant reads of its room before it answers, and what its
//! answer does there: the others can read it, and one it names by `@handle` takes the next turn, up to
//! [`MAX_HANDOFFS`] deep.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::cache::{CacheEvent, Speakers};
use super::prompts::MadeFrom;
use super::queue::{Job, Origin, HANDOFFS_PER_ROOM_PER_MINUTE};
use super::{matrix_localpart, State, Tag, Visibility, MAX_HANDOFFS, TAG_PREFIX};

impl Tag {
    /// What the ask's own room said last in front of what its search found,
    /// unless the room is graded above the assistant's clearance.
    pub(crate) fn with_talk(
        &self,
        room: Option<&str>,
        clearance: Visibility,
        speakers: Speakers,
        found: String,
    ) -> String {
        let state = self.state();
        let talk = room
            .filter(|room| State::allowed(clearance, state.area_of("chat", room)))
            .map_or_default(|room| self.events().talk(room, speakers));
        if talk.is_empty() {
            return found;
        }
        format!("The room's last messages, oldest first:\n{talk}\n\n{found}")
    }

    /// Keep an answer among the room's messages, then hand the turn on, with
    /// what the answer was made from.
    pub(crate) fn answered(&self, job: &Job, answer: &str, made_from: MadeFrom) {
        let Some(room) = job.room.as_deref() else {
            return;
        };
        let state = self.state();
        let slug = job.assistant.trim_start_matches(TAG_PREFIX);
        let name = state
            .assistants
            .iter()
            .find(|known| known.slug == slug)
            .map_or_else(|| slug.to_string(), |known| known.display.clone());
        self.events().remember(CacheEvent {
            id: format!("answer-{}", job.id),
            room: room.to_string(),
            sender: format!("@{}", job.assistant),
            sender_name: name,
            text: answer.to_string(),
        });
        if job.handoffs >= MAX_HANDOFFS || self.is_churning(room) {
            return;
        }
        let next = state
            .reached(answer, &[])
            .into_iter()
            .map(|assistant| matrix_localpart(&assistant.slug))
            .find(|next| *next != job.assistant && self.rooms().holds(room, next));
        if let Some(next) = next {
            let mut follow = Job::queued(&job.person, &next, Origin::Mention, answer);
            follow.room = Some(room.to_string());
            follow.rooms.clone_from(&job.rooms);
            follow.handoffs = job.handoffs + 1;
            follow.question_from = Some(made_from);
            let _ = self.enqueue(follow);
        }
    }

    /// Whether the room spent its handoffs for this minute, so two
    /// assistants cannot turn it into a waterfall.
    fn is_churning(&self, room: &str) -> bool {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .saturating_sub(Duration::from_mins(1))
            .as_millis();
        self.state()
            .jobs
            .iter()
            .filter(|job| job.handoffs > 0 && job.room.as_deref() == Some(room))
            .filter(|job| u128::from(job.created_ms) > since)
            .count()
            >= usize::from(HANDOFFS_PER_ROOM_PER_MINUTE)
    }
}
