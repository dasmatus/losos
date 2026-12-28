//! What lososd says in rooms: LosOS Repos's notices, LosOS Tag's
//! assistants, and a moderator's redactions.

use losos_chat_core::chat::{AgentMessage, Named};
use serde_json::Value;

use super::{AgentToolCall, Bot, Chat, ChatError, Notice, Service, ThinkingEdit};

impl Chat {
    /// Hide a message a moderator acted on: redact it as the person who
    /// sent it, which the homeserver always allows, through the
    /// application service. Its text and media are gone from every device
    /// that syncs; the room keeps a "message deleted" in its place.
    pub(crate) fn redact(
        &self,
        sender: &str,
        room: &str,
        event: &str,
        reason: &str,
    ) -> Result<(), ChatError> {
        let service = self.inner()?.service()?;
        service.redact(room, event, &service.user_id(sender), reason)
    }

    /// Join the account of the assistant `name` to `room`: an invited
    /// assistant joins the chat that invited it, so a direct chat made in
    /// the picker needs no second step.
    pub(crate) fn agent_join(
        &self,
        room: &str,
        name: &str,
        display_name: &str,
    ) -> Result<(), ChatError> {
        let service = self.inner()?.service()?;
        let agent = self.account(&service, Named::new(name, display_name))?;
        service.join(room, &agent)
    }

    /// Post a notice into `room` as LosOS Repos's account.
    pub(crate) fn git_notice(&self, room: &str, notice: &Notice) -> Result<(), ChatError> {
        let content = AgentMessage::plain(notice.text(), Some(notice.html()));
        let sent = self.post(room, Bot::Repos.named(), &content)?;
        Service::event_id(sent).map(|_| ())
    }

    /// Send an event as one of the box's own agents: LosOS Git's bot
    /// (`@losos-repos`) or a LosOS Tag assistant (`@tag-<slug>`). The
    /// application service mints the account once ([`Self::account`]) and
    /// sends as it, the only way a program posts as someone here.
    fn post(
        &self,
        room: &str,
        agent: Named<'_>,
        content: &Value,
    ) -> Result<Option<String>, ChatError> {
        let inner = self.inner()?;
        let service = inner.service()?;
        let user_id = self.account(&service, agent)?;
        let txn = inner.transaction(agent.name());
        service.send(room, ("m.room.message", &txn), &user_id, content)
    }

    /// Post a message into `room` as one of the box's own agents.
    pub(crate) fn agent_message(
        &self,
        room: &str,
        name: &str,
        display_name: &str,
        text: &str,
        html: Option<&str>,
    ) -> Result<String, ChatError> {
        let content = AgentMessage::plain(text, html);
        Service::event_id(self.post(room, Named::new(name, display_name), &content)?)
    }

    /// Rewrite one of the box's own agent messages. The same send, as an
    /// `m.replace` relation, so the chat shows it as an edit of the one
    /// line instead of a second message: an ask's "thinking" line becomes
    /// the answer when the turn is done.
    pub(crate) fn agent_edit(
        &self,
        room: &str,
        name: &str,
        display_name: &str,
        event_id: &str,
        text: &str,
    ) -> Result<(), ChatError> {
        let edit = ThinkingEdit::build()
            .event_id(event_id)
            .text(text)
            .thinking("")
            .tool_calls(&[])
            .done();
        self.agent_edit_thinking(room, name, display_name, edit)
    }

    /// Post an agent message carrying a **thinking trace**: the answer, the
    /// model's reasoning and any completed calls, which the chat draws as
    /// collapsible traces distinct from the final answer.
    pub(crate) fn agent_message_thinking(
        &self,
        room: &str,
        name: &str,
        display_name: &str,
        text: &str,
        thinking: &str,
        tool_calls: &[AgentToolCall],
    ) -> Result<String, ChatError> {
        let message = AgentMessage::build()
            .text(text)
            .thinking(thinking)
            .tool_calls(tool_calls)
            .done();
        let agent = Named::new(name, display_name);
        Service::event_id(self.post(room, agent, &message.content())?)
    }

    /// [`Self::agent_edit`] that also carries a **thinking trace** and
    /// completed calls, preserving the single edited status line.
    pub(crate) fn agent_edit_thinking(
        &self,
        room: &str,
        name: &str,
        display_name: &str,
        edit: ThinkingEdit<'_>,
    ) -> Result<(), ChatError> {
        self.post(room, Named::new(name, display_name), &edit.content())
            .map(|_| ())
    }

    /// Matrix `m.typing` for one of the box's own agents, as the bot's
    /// user. The chat shows the bot's typing indicator alongside human
    /// typing, preserving the separate one-line status. Best-effort.
    pub(crate) fn agent_typing(
        &self,
        room: &str,
        name: &str,
        display_name: &str,
        typing: bool,
    ) -> Result<(), ChatError> {
        let service = self.inner()?.service()?;
        let agent = self.account(&service, Named::new(name, display_name))?;
        service.typing(room, &agent, typing)
    }

    /// Wait up to 15 s for news in the rooms of an assistant, and return it
    /// with where the next pull goes on.
    pub(crate) fn assistant_sync(
        &self,
        name: &str,
        since: Option<&str>,
    ) -> Result<(String, Value), ChatError> {
        self.inner()?.service()?.assistant_sync(name, since)
    }

    /// Have an assistant leave a room, or turn down its invitation, saying why.
    pub(crate) fn assistant_leave(
        &self,
        name: &str,
        room: &str,
        reason: &str,
    ) -> Result<(), ChatError> {
        self.inner()?.service()?.assistant_leave(name, room, reason)
    }
}
