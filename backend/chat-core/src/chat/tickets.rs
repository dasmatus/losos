//! The one-time tickets of single sign-on for other Matrix apps (Element
//! and the rest), and the CAS 2.0 check Synapse makes of one. Times are read
//! off one clock that only goes forward, as the time since its start.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use core::fmt::Write as _;
use core::time::Duration;

use super::{ChatError, Encoded as _};

/// The limits on single sign-on tickets.
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
enum TicketLimit {
    /// Seconds a ticket lasts: the browser goes straight on to Synapse.
    LifetimeSecs = 60,
    /// Tickets that may wait at once.
    Waiting = 256,
    /// Tickets one person may have waiting, so nobody holds them all.
    WaitingEach = 4,
    /// The longest address an app may be sent back to, in bytes.
    Redirect = 2048,
}

impl TicketLimit {
    fn value(self) -> u16 {
        self as u16
    }
}

/// A ticket: it opens one sign-in, for `name`, back to `redirect`, within
/// a minute of `made`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Ticket {
    name: String,
    display_name: String,
    redirect: String,
    made: Duration,
}

impl Ticket {
    /// Whether an app may be sent back to `redirect` at all.
    ///
    /// # Errors
    /// When it is no address, or one too long.
    pub fn check_redirect(redirect: &str) -> Result<(), ChatError> {
        if redirect.is_empty() || redirect.len() > usize::from(TicketLimit::Redirect.value()) {
            return Err(ChatError::NotForYou("no app to sign in to".to_string()));
        }
        Ok(())
    }

    /// A ticket's text, from random bytes.
    #[must_use]
    pub fn id(random: &[u8]) -> String {
        let start = String::from("ST-");
        random.iter().fold(start, |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
    }

    /// Where the browser takes the ticket `id`: Synapse's CAS ticket
    /// address on this same host.
    #[must_use]
    pub fn next(redirect: &str, id: &str) -> String {
        format!(
            "/_matrix/client/r0/login/cas/ticket?redirectUrl={}&ticket={id}",
            redirect.encoded()
        )
    }

    /// Whether the ticket is too old to open anything.
    fn has_expired(&self, now: Duration) -> bool {
        let lifetime = Duration::from_secs(u64::from(TicketLimit::LifetimeSecs.value()));
        now.saturating_sub(self.made) >= lifetime
    }

    /// Whether `service` is Synapse's own address for this ticket on
    /// `server_name`, with the app's redirect in it.
    fn is_for(&self, service: &str, server_name: &str) -> bool {
        let Ok(service) = url::Url::parse(service) else {
            return false;
        };
        let base = format!(
            "{}://{}{}",
            service.scheme(),
            service.host_str().unwrap_or(""),
            service.path()
        );
        let mut query = service.query_pairs();
        base == format!("https://{server_name}/_matrix/client/r0/login/cas/ticket")
            && query
                .find(|(key, _)| key == "redirectUrl")
                .is_some_and(|(_, redirect)| redirect == self.redirect)
    }
}

/// The tickets not yet checked.
#[derive(Debug, Default)]
pub struct Tickets(BTreeMap<String, Ticket>);

impl Tickets {
    /// Keep a ticket under its text `id`, and drop those too old.
    ///
    /// # Errors
    /// When too many are waiting, of everyone's or of this person's.
    pub fn put(&mut self, id: String, ticket: Ticket) -> Result<(), ChatError> {
        self.0
            .retain(|_, waiting| !waiting.has_expired(ticket.made));
        if self.0.len() >= usize::from(TicketLimit::Waiting.value()) {
            return Err(ChatError::NotUp);
        }
        let theirs = self.0.values().filter(|one| one.name == ticket.name);
        if theirs.count() >= usize::from(TicketLimit::WaitingEach.value()) {
            return Err(ChatError::NotForYou(
                "finish the sign-ins already started first".to_string(),
            ));
        }
        self.0.insert(id, ticket);
        Ok(())
    }

    /// Synapse's question about a ticket, as CAS 2.0 asks it, answered in
    /// CAS's XML. A ticket answers once, within a minute, and only for the
    /// address it was made for; the answer names the person.
    pub fn validate(
        &mut self,
        id: &str,
        service: &str,
        server_name: &str,
        now: Duration,
    ) -> String {
        let found = self.0.remove(id).filter(|found| !found.has_expired(now));
        let Some(found) = found else {
            return Self::refusal("INVALID_TICKET");
        };
        if !found.is_for(service, server_name) {
            return Self::refusal("INVALID_SERVICE");
        }
        format!(
            "<cas:serviceResponse xmlns:cas=\"http://www.yale.edu/tp/cas\">\
             <cas:authenticationSuccess><cas:user>{}</cas:user>\
             <cas:attributes><cas:displayname>{}</cas:displayname></cas:attributes>\
             </cas:authenticationSuccess></cas:serviceResponse>",
            found.name.xml_escaped(),
            found.display_name.xml_escaped()
        )
    }

    fn refusal(code: &str) -> String {
        format!(
            "<cas:serviceResponse xmlns:cas=\"http://www.yale.edu/tp/cas\">\
             <cas:authenticationFailure code=\"{code}\">refused</cas:authenticationFailure>\
             </cas:serviceResponse>"
        )
    }
}

/// Text made safe for an XML element.
trait XmlEscaped {
    /// The text with the five characters XML gives meaning escaped.
    fn xml_escaped(&self) -> String;
}

impl XmlEscaped for str {
    fn xml_escaped(&self) -> String {
        self.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }
}

#[cfg(test)]
mod tests;
