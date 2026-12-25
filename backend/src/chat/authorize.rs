//! `/internal/chat/authz`: which requests nginx lets through to the
//! homeserver.

use losos_chat_core::chat::Refusal;

use super::{Asked, Chat, ChatError, Verdict};
use crate::people::People;

impl Chat {
    /// May this request reach the homeserver? `token` is the Matrix token
    /// it carries, if any. `muted` says whether a moderator has muted
    /// someone (`crate::moderation`): they keep reading, and nothing they
    /// would say reaches a room.
    pub(crate) fn authorize(
        &self,
        people: &People,
        asked: &Asked,
        token: Option<&str>,
        muted: &dyn Fn(&str) -> bool,
    ) -> Result<Verdict, ChatError> {
        let inner = self.inner()?;
        let url = asked.original_url();
        if asked.is_app() {
            return self.authorize_app(people, asked, token, muted);
        }
        let Some((name, groups)) = inner.asking.ask(inner.gate.as_ref(), asked)? else {
            tracing::info!(%url, "chat: LosOS Login does not know the cookie");
            return Ok(Verdict::SignIn);
        };
        // Still on the box: LosOS Login reads the people file on every
        // request, and so does this.
        let Some(person) = people.get(&name).ok().flatten() else {
            tracing::info!(%url, %name, "chat: no such person");
            return Ok(Verdict::SignIn);
        };
        let held = Self::is_held(person.groups()) || Self::is_held(&groups);
        if Self::refuses(asked, person.name(), held, muted) {
            return Ok(Verdict::Refuse);
        }
        let Some(token) = token.filter(|given| !given.is_empty()) else {
            return Ok(Verdict::Allow);
        };
        match inner.owner_of(token)? {
            Some(owner) if *owner.user_id() == self.user_id(person.name())? => Ok(Verdict::Allow),
            Some(owner) => {
                let owner = owner.user_id();
                tracing::info!(%url, %owner, name = %person.name(), "chat: someone else's token");
                Ok(Verdict::Refuse)
            }
            // A token the homeserver does not know: let the homeserver say
            // so, in its own words, so the page signs the device in again.
            None => Ok(Verdict::Allow),
        }
    }

    /// A request with no LosOS Login cookie: another Matrix app, which
    /// signed in with single sign-on and holds only its Matrix token. It
    /// goes on when the token's device is not a page's, and its person is on
    /// the box, not held, and not muted for what the request does. Without a
    /// token only the steps of signing in go on.
    fn authorize_app(
        &self,
        people: &People,
        asked: &Asked,
        token: Option<&str>,
        muted: &dyn Fn(&str) -> bool,
    ) -> Result<Verdict, ChatError> {
        let inner = self.inner()?;
        let url = asked.original_url();
        let Some(token) = token.filter(|given| !given.is_empty()) else {
            if asked.signs_in() {
                return Ok(Verdict::Allow);
            }
            tracing::info!(%url, "chat: no LosOS Login cookie and no token");
            return Ok(Verdict::SignIn);
        };
        // A token the homeserver does not know: sign in again (nginx answers
        // M_UNKNOWN_TOKEN), never on to Synapse unchecked.
        let Some(owner) = inner.owner_of(token)? else {
            tracing::info!(%url, "chat: a token the homeserver does not know");
            return Ok(Verdict::SignIn);
        };
        if inner.is_page_device(&owner) {
            tracing::info!(%url, "chat: a LosOS Chat device without its LosOS Login session");
            return Ok(Verdict::SignIn);
        }
        let Some(name) = owner.name_on(inner.server_name()) else {
            return Ok(Verdict::Refuse);
        };
        let Some(person) = people.get(name).ok().flatten() else {
            tracing::info!(%url, %name, "chat: a token of someone not on the box");
            return Ok(Verdict::Refuse);
        };
        let held = Self::is_held(person.groups());
        if Self::refuses(asked, person.name(), held, muted) {
            return Ok(Verdict::Refuse);
        }
        Ok(Verdict::Allow)
    }

    /// Whether the person `name` may not make this request, whatever token
    /// it carries.
    fn refuses(asked: &Asked, name: &str, held: bool, muted: &dyn Fn(&str) -> bool) -> bool {
        let refusal = asked.refusal(held, || muted(name));
        if refusal == Some(Refusal::Muted) {
            tracing::info!(url = %asked.original_url(), %name, "chat: muted");
        }
        refusal.is_some()
    }
}
