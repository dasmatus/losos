//! Revocation (RFC 7009), for the public clients at sign-out, and
//! introspection (RFC 7662), for lososd, which authenticates with HTTP
//! Basic and its secret. An access token is active only at the name it was
//! issued at, until it expires, while its person may hold one.

use super::codes::Opaque;
use super::problem::Problem;
use super::Oauth;
use base64::Engine;
use serde_json::{json, Value};

impl Oauth {
    /// Hand back `token` of `client_id`. A refresh token ends its whole
    /// grant; an unknown token is not an error.
    ///
    /// # Errors
    /// For an unknown client, another client's token, or a store failure.
    pub fn revoke(&self, client_id: &str, token: &str) -> Result<(), Problem> {
        if self.clients.get(client_id).is_none() {
            return Err(Problem::InvalidClient);
        }
        let digest = Opaque::digest(token);
        let row = self
            .grants
            .token(&digest)
            .map_err(|e| Problem::logged(&e))?;
        let Some(row) = row else { return Ok(()) };
        if *row.client() != client_id {
            return Err(Problem::UnauthorizedClient);
        }
        let ended = match row.kind() {
            Opaque::Refresh => self.grants.end_grant(row.grant_id()),
            Opaque::Access | Opaque::Device => self.grants.end_token(&digest),
        };
        ended.map(|_| ()).map_err(|e| Problem::logged(&e))
    }

    /// The client id and secret in an `Authorization: Basic` header.
    #[must_use]
    pub fn basic(header: &str) -> Option<(String, String)> {
        let (scheme, encoded) = header.trim().split_once(' ')?;
        if !scheme.eq_ignore_ascii_case("basic") {
            return None;
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded.trim())
            .ok()?;
        let text = String::from_utf8(bytes).ok()?;
        let (id, secret) = text.split_once(':')?;
        Some((id.to_owned(), secret.to_owned()))
    }

    /// Whether `header` names a client that may introspect, with its secret.
    #[must_use]
    pub fn introspector(&self, header: Option<&str>) -> bool {
        let Some((id, secret)) = header.and_then(Self::basic) else {
            return false;
        };
        self.clients.get(&id).is_some_and(|client| {
            client.introspect()
                && client
                    .secret()
                    .as_ref()
                    .is_some_and(|digest| digest.matches(&secret, &crate::ring_crypto::RingCrypto))
        })
    }

    /// What lososd is told about `token`, asked at `host`.
    ///
    /// # Errors
    /// `invalid_client` when `header` is not an introspecting client's.
    pub fn introspect(
        &self,
        header: Option<&str>,
        token: &str,
        host: &str,
        now: u64,
    ) -> Result<Value, Problem> {
        if !self.introspector(header) {
            return Err(Problem::InvalidClient);
        }
        let row = self
            .grants
            .token(&Opaque::digest(token))
            .map_err(|e| Problem::logged(&e))?;
        let live = row.filter(|row| {
            row.kind() == Opaque::Access
                && now < row.expires()
                && row.host().eq_ignore_ascii_case(host)
        });
        let Some(row) = live else {
            return Ok(json!({ "active": false }));
        };
        if self.holder(row.name()).is_none() {
            if let Err(e) = self.grants.end_person(row.name()) {
                tracing::error!(error = %e, "ending a held person's tokens");
            }
            return Ok(json!({ "active": false }));
        }
        if !self.still_held(&row) {
            if let Err(e) = self.grants.end_grant(row.grant_id()) {
                tracing::error!(error = %e, "ending an old grant");
            }
            return Ok(json!({ "active": false }));
        }
        Ok(json!({
            "active": true,
            "client_id": row.client(),
            "username": row.name(),
            "scope": row.scope(),
            "token_type": "Bearer",
            "exp": row.expires(),
            "iat": row.issued(),
            "aud": [row.client()],
        }))
    }
}
