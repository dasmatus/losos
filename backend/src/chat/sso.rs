//! Single sign-on for other Matrix apps (Element and the rest): who may
//! pass without a LosOS Login cookie, and the one-time tickets lososd
//! hands Synapse's CAS sign-in. Synapse checks them in [`super::cas`].

use std::time::{Duration, Instant};

use super::{encode, lock, shown_name, speaks, Asked, Chat, ChatError, Verdict};

/// A single sign-on ticket ([`Chat::sso_ticket`]): it opens one sign-in,
/// for `name`, back to `redirect`, within [`TicketLimit::LifetimeSecs`].
#[derive(Debug, Clone)]
pub(super) struct Ticket {
    pub(super) name: String,
    pub(super) display_name: String,
    pub(super) redirect: String,
    pub(super) made: Instant,
}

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
}

impl TicketLimit {
    fn value(self) -> u16 {
        self as u16
    }
}

impl Ticket {
    /// Whether the ticket is too old to open anything.
    pub(super) fn has_expired(&self) -> bool {
        self.made.elapsed() >= Duration::from_secs(u64::from(TicketLimit::LifetimeSecs.value()))
    }
}

impl Chat {
    /// A request with no LosOS Login cookie: another Matrix app, which
    /// signed in with single sign-on and holds only its Matrix token. It
    /// goes on when the token's device is not a LosOS Chat page's, and its
    /// person is still on the box, not held, and not muted for what the
    /// request does. Without a token only the steps of signing in go on.
    pub(super) fn authorize_app(
        &self,
        people: &crate::people::People,
        asked: &Asked,
        token: Option<&str>,
        muted: &dyn Fn(&str) -> bool,
    ) -> Result<Verdict, ChatError> {
        let inner = self.inner()?;
        let url = &asked.original_url;
        let Some(token) = token.filter(|t| !t.is_empty()) else {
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
        let Some(name) = owner
            .user_id
            .strip_prefix('@')
            .and_then(|id| id.strip_suffix(&format!(":{}", inner.config.server_name)))
        else {
            return Ok(Verdict::Refuse);
        };
        let Some(person) = people.get(name).ok().flatten() else {
            tracing::info!(%url, %name, "chat: a token of someone not on the box");
            return Ok(Verdict::Refuse);
        };
        if person.groups.iter().any(|g| g == crate::people::LOCKED) {
            return Ok(Verdict::Refuse);
        }
        if muted(&person.name) && speaks(&asked.original_method, url) {
            tracing::info!(%url, name = %person.name, "chat: muted");
            return Ok(Verdict::Refuse);
        }
        Ok(Verdict::Allow)
    }

    /// `GET /api/chat/sso?redirectUrl=` (which nginx reaches from Synapse's
    /// `/login/sso/redirect`, behind LosOS Login): make the person's
    /// account if it is not there yet and a ticket for one sign-in. The
    /// answer is where the browser goes next: Synapse's CAS ticket address
    /// on this same host, which checks the ticket with [`Chat::cas_validate`]
    /// and sends the app its login token.
    pub(crate) fn sso_ticket(
        &self,
        people: &crate::people::People,
        person: &crate::people::Person,
        redirect: &str,
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        if person.groups.iter().any(|g| g == crate::people::LOCKED) {
            return Err(ChatError::NotForYou(
                "finish what LosOS Login asks of your account first".to_string(),
            ));
        }
        if redirect.is_empty() || redirect.len() > 2048 {
            return Err(ChatError::NotForYou("no app to sign in to".to_string()));
        }
        // Before the first app device exists, so it is never taken for a page's.
        inner.list_page_devices(people)?;
        let token = inner.as_token()?;
        self.account(&token, &person.name, &person.display_name)?;
        let mut bytes = [0u8; 24];
        rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut bytes);
        let ticket: String = std::iter::once("ST-".to_string())
            .chain(bytes.iter().map(|b| format!("{b:02x}")))
            .collect();
        {
            let mut tickets = lock(&inner.tickets);
            tickets.retain(|_, t| !t.has_expired());
            if tickets.len() >= usize::from(TicketLimit::Waiting.value()) {
                return Err(ChatError::NotUp);
            }
            let theirs = tickets.values().filter(|t| t.name == person.name).count();
            if theirs >= usize::from(TicketLimit::WaitingEach.value()) {
                return Err(ChatError::NotForYou(
                    "finish the sign-ins already started first".to_string(),
                ));
            }
            tickets.insert(
                ticket.clone(),
                Ticket {
                    name: person.name.clone(),
                    display_name: shown_name(person),
                    redirect: redirect.to_string(),
                    made: Instant::now(),
                },
            );
        }
        Ok(format!(
            "/_matrix/client/r0/login/cas/ticket?redirectUrl={}&ticket={ticket}",
            encode(redirect)
        ))
    }
}

impl Asked {
    /// Whether this is a step of signing in, which an app takes before it
    /// has a token: the versions, the login flows, the login itself and the
    /// single sign-on addresses the browser passes through.
    fn signs_in(&self) -> bool {
        let method = self.original_method.as_str();
        let url = self.original_url.as_str();
        let path = url::Url::parse(url).map_or_else(
            |_| url.split('?').next().unwrap_or(url).to_string(),
            |u| u.path().to_string(),
        );
        let get = method.eq_ignore_ascii_case("GET") || method.eq_ignore_ascii_case("HEAD");
        let post = method.eq_ignore_ascii_case("POST");
        let login = ["/_matrix/client/r0/login", "/_matrix/client/v3/login"];
        (path == "/_matrix/client/versions" && get)
            || (login.contains(&path.as_str()) && (get || post))
            || (get
                && login.iter().any(|l| {
                    path.strip_prefix(l).is_some_and(|rest| {
                        rest == "/cas/ticket" || rest.starts_with("/sso/redirect")
                    })
                }))
    }
}
