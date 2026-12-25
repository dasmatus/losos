//! Single sign-on for other Matrix apps (Element and the rest): the
//! one-time tickets lososd hands Synapse's CAS sign-in, and Synapse's check
//! of one on loopback.

use losos_chat_core::chat::Ticket;

use super::{Chat, ChatError, Inner};
use crate::people::{People, Person};

impl Chat {
    /// `GET /api/chat/sso?redirectUrl=` (which nginx reaches from Synapse's
    /// `/login/sso/redirect`, behind LosOS Login): make the person's
    /// account if it is not there yet and a ticket for one sign-in. The
    /// answer is where the browser goes next: Synapse's own address, which
    /// checks the ticket ([`Chat::cas_validate`]) and signs the app in.
    pub(crate) fn sso_ticket(
        &self,
        people: &People,
        person: &Person,
        redirect: &str,
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        if Self::is_held(person.groups()) {
            return Err(ChatError::held());
        }
        Ticket::check_redirect(redirect)?;
        // Before the first app device exists, so it is never taken for a page's.
        inner.list_page_devices(people)?;
        let who = Self::named(person);
        self.account(&inner.service()?, who)?;
        let mut random = [0u8; 24];
        rand::fill(&mut random);
        let id = Ticket::id(&random);
        let mut tickets = Inner::lock(&inner.tickets);
        let ticket = Ticket::build()
            .name(person.name().clone())
            .display_name(who.shown().to_string())
            .redirect(redirect.to_string())
            .made(inner.now())
            .done();
        tickets.put(id.clone(), ticket)?;
        Ok(Ticket::next(redirect, &id))
    }

    /// `GET /internal/chat/cas/proxyValidate?ticket=&service=`: Synapse's
    /// question about a ticket, answered as CAS 2.0 does. The name in the
    /// answer is what Synapse maps to the person's existing account.
    pub(crate) fn cas_validate(&self, ticket: &str, service: &str) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let mut tickets = Inner::lock(&inner.tickets);
        Ok(tickets.validate(ticket, service, inner.server_name(), inner.now()))
    }
}
