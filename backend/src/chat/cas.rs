//! The CAS 2.0 check Synapse makes of a single sign-on ticket
//! ([`Chat::sso_ticket`]), on loopback.

use super::{lock, Chat, ChatError};

impl Chat {
    /// `GET /internal/chat/cas/proxyValidate?ticket=&service=`: Synapse's
    /// question about a ticket, as CAS 2.0 asks it. A ticket answers once,
    /// within a minute, and only for the address it was made for. The
    /// answer is CAS's XML: the person's name, which Synapse maps to their
    /// existing account, and their display name.
    pub(crate) fn cas_validate(&self, ticket: &str, service: &str) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let refuse = |code: &str| {
            Ok(format!(
                "<cas:serviceResponse xmlns:cas=\"http://www.yale.edu/tp/cas\">\
                 <cas:authenticationFailure code=\"{code}\">refused</cas:authenticationFailure>\
                 </cas:serviceResponse>"
            ))
        };
        let Some(found) = lock(&inner.tickets).remove(ticket) else {
            return refuse("INVALID_TICKET");
        };
        if found.has_expired() {
            return refuse("INVALID_TICKET");
        }
        // Synapse's own address for the ticket, with the app's redirect.
        let ours = format!(
            "https://{}/_matrix/client/r0/login/cas/ticket",
            inner.config.server_name
        );
        let redirect = url::Url::parse(service).ok().and_then(|u| {
            let base = format!(
                "{}://{}{}",
                u.scheme(),
                u.host_str().unwrap_or(""),
                u.path()
            );
            (base == ours).then(|| {
                u.query_pairs()
                    .find(|(k, _)| k == "redirectUrl")
                    .map(|(_, v)| v.into_owned())
            })?
        });
        if redirect.as_deref() != Some(found.redirect.as_str()) {
            return refuse("INVALID_SERVICE");
        }
        Ok(format!(
            "<cas:serviceResponse xmlns:cas=\"http://www.yale.edu/tp/cas\">\
             <cas:authenticationSuccess><cas:user>{}</cas:user>\
             <cas:attributes><cas:displayname>{}</cas:displayname></cas:attributes>\
             </cas:authenticationSuccess></cas:serviceResponse>",
            found.name.xml_escaped(),
            found.display_name.xml_escaped()
        ))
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
