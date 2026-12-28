//! What one assistant does with a message it heard ([`super::tag_hear`]):
//! remember it, and queue an ask when it names the assistant.

use super::tag_hear::Listener;
use crate::http::tag::material::TagMaterial;
use crate::http::tag::reader::TagReader;
use crate::tag::cache::CacheEvent;
use crate::tag::heard::Heard;
use crate::tag::queue::{Fresh, Origin};

impl Listener {
    pub(super) fn remember(&self, room: &str, heard: &Heard) {
        self.api().tag.events().remember(
            CacheEvent::build()
                .id(heard.id().clone())
                .room(room.to_string())
                .sender(heard.sender().clone())
                .sender_name(Self::localpart(heard.sender()).to_string())
                .text(heard.text().clone())
                .done(),
        );
    }

    fn localpart(user: &str) -> &str {
        user.strip_prefix('@')
            .and_then(|rest| rest.split_once(':'))
            .map_or(user, |(name, _)| name)
    }

    /// Queue the ask when the message names this assistant, or when its
    /// sender is alone with it.
    pub(super) fn ask(&self, user: &str, room: &str, heard: &Heard) {
        let state = self.api().tag.state();
        let alone = self.api().tag.rooms().alone_with(room, heard.sender());
        let reached = state.reached(heard.text(), heard.named());
        let assistant = reached
            .into_iter()
            .find(|named| *named.slug() == *self.assistant().slug())
            .or_else(|| {
                let alone = alone.is_some_and(|name| name == *self.name());
                state
                    .assistants()
                    .iter()
                    .find(|one| alone && *one.slug() == *self.assistant().slug())
            });
        let Some(assistant) = assistant else {
            return;
        };
        // Only a person of this box asks from the box's data: a sender from
        // another server, or a name LosOS Login does not know, is heard and
        // never answered.
        let Some(asker) = self.local_person(user, heard.sender()) else {
            tracing::info!(sender = %heard.sender(), "a mention from outside the box's people went unanswered");
            return;
        };
        let reader = TagReader::tag_reader_of(self.api(), &asker);
        let question = heard.question(&state);
        let mut job = Fresh::ask(reader.name(), self.name(), Origin::Mention, &question);
        job.set_room(Some(room.to_string()));
        job.set_material(
            TagMaterial::tag_material(self.api(), &reader, assistant.clearance(), &question).ok(),
        );
        job.set_rooms(reader.rooms().iter().cloned().collect());
        if let Err(error) = self.api().tag.enqueue(job) {
            tracing::warn!(%error, "the tag took no ask");
        }
    }

    /// The person of this box behind a Matrix sender: one on the
    /// assistant's own server, under a name LosOS Login knows.
    fn local_person(&self, user: &str, sender: &str) -> Option<crate::people::Person> {
        let (_, here) = user.split_once(':')?;
        let (_, theirs) = sender.split_once(':')?;
        if here != theirs {
            return None;
        }
        self.api()
            .people
            .get(Self::localpart(sender))
            .ok()
            .flatten()
    }
}
