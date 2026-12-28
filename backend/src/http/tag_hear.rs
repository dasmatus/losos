//! One assistant of LosOS Tag in LosOS Chat: an ordinary Matrix user that
//! joins the rooms it is invited to, hears what is said there, and queues
//! an ask for each message that names it.

use actix_web::web;
use serde_json::{Map, Value};

use super::Api;
use crate::chat::ChatError;
use crate::tag::heard::Heard;
use crate::tag::Assistant;

/// The assistant's own sync loop.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(super) struct Listener {
    api: web::Data<Api>,
    /// The assistant as it was when the loop started.
    assistant: Assistant,
    /// Its Matrix localpart, `tag-<slug>`.
    name: String,
}

impl Listener {
    pub(super) fn new(api: web::Data<Api>, assistant: Assistant) -> Self {
        let name = crate::tag::TagName::matrix_localpart(assistant.slug());
        Listener {
            api,
            assistant,
            name,
        }
    }

    /// Sync until the assistant changes or the homeserver fails.
    pub(super) fn run(&self) {
        if let Err(error) = self.listen() {
            tracing::warn!(%error, agent = %self.name, "an assistant stopped hearing its rooms");
        }
    }

    fn listen(&self) -> Result<(), ChatError> {
        let user = self
            .api
            .chat
            .ensure_agent(&self.name, self.assistant.display())?;
        let mut since: Option<String> = None;
        while self.is_current() {
            let (next, body) = self.api.chat.assistant_sync(&self.name, since.as_deref())?;
            // The first pull is what was said before this start: it is
            // remembered, and nothing in it is asked again.
            self.hear(&user, &body, since.is_some());
            since = Some(next);
        }
        Ok(())
    }

    /// Whether the assistant is still on, under the same name.
    fn is_current(&self) -> bool {
        self.api.tag.state().assistants().iter().any(|now| {
            *now.slug() == *self.assistant.slug()
                && now.enabled()
                && *now.display() == *self.assistant.display()
        })
    }

    fn hear(&self, user: &str, body: &Value, asks: bool) {
        for room in Self::rooms(body, "/rooms/leave").keys() {
            self.api.tag.rooms().left(room, user);
        }
        for (room, invited) in Self::rooms(body, "/rooms/invite") {
            self.accept(&room, &invited);
        }
        for (room, pulled) in Self::rooms(body, "/rooms/join") {
            self.hear_room(user, &room, &pulled, asks);
        }
    }

    fn rooms(body: &Value, at: &str) -> Map<String, Value> {
        body.pointer(at)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default()
    }

    fn events<'a>(pulled: &'a Value, at: &str) -> &'a [Value] {
        pulled
            .pointer(at)
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice)
    }

    fn is_encrypted(events: &[Value]) -> bool {
        events
            .iter()
            .any(|event| event.get("type").and_then(Value::as_str) == Some("m.room.encryption"))
    }

    /// Join the room, unless its messages would be sealed from the assistant.
    fn accept(&self, room: &str, invited: &Value) {
        if Self::is_encrypted(Self::events(invited, "/invite_state/events")) {
            self.leave_encrypted(room);
            return;
        }
        let display = self.assistant.display();
        match self.api.chat.agent_join(room, &self.name, display) {
            Ok(()) => tracing::info!(%room, agent = %self.name, "an assistant joined a room"),
            Err(error) => {
                tracing::warn!(%error, %room, agent = %self.name, "an invited assistant could not join");
            }
        }
    }

    /// An assistant holds no keys, so it could only sit there unanswering.
    fn leave_encrypted(&self, room: &str) {
        let reason = "Assistants can't read encrypted rooms.";
        match self.api.chat.assistant_leave(&self.name, room, reason) {
            Ok(()) => {
                tracing::info!(%room, agent = %self.name, "an assistant left an encrypted room");
            }
            Err(error) => {
                tracing::warn!(%error, %room, agent = %self.name, "an assistant could not leave");
            }
        }
    }

    /// One joined room's news. What was said before the assistant was
    /// invited is remembered for its answers, and asks nothing.
    fn hear_room(&self, user: &str, room: &str, pulled: &Value, asks: bool) {
        let state = Self::events(pulled, "/state/events");
        let timeline = Self::events(pulled, "/timeline/events");
        if Self::is_encrypted(state) || Self::is_encrypted(timeline) {
            self.leave_encrypted(room);
            return;
        }
        let invited = timeline.iter().rposition(|event| {
            event.get("state_key").and_then(Value::as_str) == Some(user)
                && event.pointer("/content/membership").and_then(Value::as_str) == Some("invite")
        });
        for event in state {
            self.api.tag.rooms().seen(room, event);
        }
        for (at, event) in timeline.iter().enumerate() {
            if event.get("type").and_then(Value::as_str) == Some("m.room.member") {
                self.api.tag.rooms().seen(room, event);
            } else if let Some(heard) = Heard::read(event) {
                self.remember(room, &heard);
                if asks && invited.is_none_or(|invited| at > invited) {
                    self.ask(user, room, &heard);
                }
            }
        }
    }
}
