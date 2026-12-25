//! Making the call on the box itself.

use super::{hop, Inner};
use hop::{Hop, RawCall};

/// Making the call on the box itself.
pub(crate) struct Forward;

impl Forward {
    /// Run one call against this daemon's own API on `port`, as the web UI
    /// would: the admin token in the header, `remote` as the address the
    /// throttle and the audit log see, and `person`, when the token has an
    /// owner, as the one the call runs as.
    pub(crate) fn forward(
        port: u16,
        admin_token: &str,
        remote: &str,
        person: Option<&str>,
        method: &str,
        path: &str,
        body: &serde_json::Value,
    ) -> std::io::Result<Inner> {
        // A string body goes as raw text: `/api/apply` takes Nix, not JSON, and
        // the web UI sends it as text/plain. Everything else is JSON.
        let (payload, content_type) = match body {
            serde_json::Value::Null => (Vec::new(), None),
            serde_json::Value::String(text) => (text.as_bytes().to_vec(), Some("text/plain")),
            other => (serde_json::to_vec(other)?, Some("application/json")),
        };
        let hop = Hop::build()
            .port(port)
            .admin_token(Some(admin_token))
            .remote(remote)
            .person(person)
            .passed(&[])
            .terminal(true)
            .done();
        let call = RawCall::build()
            .method(method)
            .path(path)
            .content_type(content_type)
            .payload(&payload)
            .done();
        let raw = hop.send(&call)?;
        Ok(Inner {
            status: raw.status(),
            body: raw.json_or_text(),
        })
    }
}
