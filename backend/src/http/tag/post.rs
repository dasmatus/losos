//! LosOS Tag's answers, posted where they were asked for.

use crate::http::Api;
use actix_web::web;

/// How an ask's answer goes back into the room it came from: the api's own
/// chat, as the assistant, whose display name the tag's own list carries.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(in crate::http) struct TagPost {
    api: web::Data<Api>,
}

impl TagPost {
    /// The assistant's Matrix localpart and the name the room shows.
    fn names(&self, assistant: &str) -> (String, String) {
        let slug = assistant
            .strip_prefix(crate::tag::TagName::Prefix.text())
            .unwrap_or(assistant);
        let display = self
            .api
            .tag
            .state()
            .assistants()
            .iter()
            .find(|a| *a.slug() == slug)
            .map_or_else(|| slug.to_string(), |a| a.display().clone());
        (crate::tag::TagName::matrix_localpart(slug), display)
    }

    fn line(&self, assistant: &str, step: &str) -> String {
        format!("{} {step}…", self.names(assistant).1)
    }
}

impl TagPost {
    /// Post the final answer plus its traces as a fresh message.
    fn post_thinking(
        &self,
        room: &str,
        assistant: &str,
        text: &str,
        thinking: &str,
        tool_calls: &[crate::chat::AgentToolCall],
    ) -> Result<(), String> {
        let (slug, display) = self.names(assistant);
        self.api
            .chat
            .agent_message_thinking(room, &slug, &display, text, thinking, tool_calls)
            .map(|_| ())
            .map_err(|e| format!("{e:#}"))
    }
}

impl crate::tag::queue::Post for TagPost {
    fn post(&self, room: &str, assistant: &str, answer: &str) -> Result<(), String> {
        let (slug, display) = self.names(assistant);
        self.api
            .chat
            .agent_message(room, &slug, &display, answer, None)
            .map(|_| ())
            .map_err(|e| format!("{e:#}"))
    }

    fn began(&self, room: &str, assistant: &str, step: &str) -> Result<Option<String>, String> {
        let (slug, display) = self.names(assistant);
        // typing indicator on the bot's own Matrix user + one-line status:
        let _ = self.api.chat.agent_typing(room, &slug, &display, true);
        self.api
            .chat
            .agent_message(room, &slug, &display, &self.line(assistant, step), None)
            .map(Some)
            .map_err(|e| format!("{e:#}"))
    }

    fn step(&self, room: &str, assistant: &str, message: &str, step: &str) -> Result<(), String> {
        let (slug, display) = self.names(assistant);
        self.api
            .chat
            .agent_edit(room, &slug, &display, message, &self.line(assistant, step))
            .map_err(|e| format!("{e:#}"))
    }

    fn finish(
        &self,
        room: &str,
        assistant: &str,
        text: &str,
        message: Option<&str>,
        thinking: &str,
        tool_calls: &[crate::chat::AgentToolCall],
    ) -> Result<(), String> {
        let (slug, display) = self.names(assistant);
        let _ = self.api.chat.agent_typing(room, &slug, &display, false);
        let Some(message) = message else {
            return self.post_thinking(room, assistant, text, thinking, tool_calls);
        };
        match self.api.chat.agent_edit_thinking(
            room,
            &slug,
            &display,
            crate::chat::ThinkingEdit::build()
                .event_id(message)
                .text(text)
                .thinking(thinking)
                .tool_calls(tool_calls)
                .done(),
        ) {
            // An edit that the homeserver refuses must not swallow the
            // answer: post it as its own message instead.
            Ok(()) => Ok(()),
            Err(_) => self.post_thinking(room, assistant, text, thinking, tool_calls),
        }
    }
}
