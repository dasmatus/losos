//! Renewing a companion's sign-in, and ending it.

use super::{http_for, post_form, signed_out, Companion, Tokens, CLIENT_ID};
use crate::http::Http;
use crate::problem::{Problem, Result};

/// Renewing a companion's sign-in, and ending it.
pub struct SessionEnd;

impl SessionEnd {
    /// A new access token for `c`, from its refresh token.
    pub(super) fn refreshed(http: &Http, companion: &Companion, now: i64) -> Result<Companion> {
        let r = post_form(
            http,
            &format!("{}/auth/api/oidc/token", companion.url),
            &companion.url,
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &companion.refresh_token),
                ("client_id", CLIENT_ID),
            ],
        )?;
        if r.status() != 200 {
            return Err(signed_out(&companion.url));
        }
        let t: Tokens = serde_json::from_str(r.body())
            .map_err(|e| Problem::new("losos::login", e.to_string()))?;
        Ok(Companion {
            url: companion.url.clone(),
            tls_pin: companion.tls_pin.clone(),
            access_token: t.access_token,
            expires_at: now + t.expires_in.unwrap_or(3600),
            refresh_token: t
                .refresh_token
                .unwrap_or_else(|| companion.refresh_token.clone()),
        })
    }

    /// Hand both tokens back to the box (RFC 7009): the box ends the sign-in.
    /// False when it did not answer; the keychain item goes either way, and
    /// the sign-in then lasts until it runs out.
    #[must_use]
    pub fn sign_out(companion: &Companion) -> bool {
        let http = http_for(companion.tls_pin.as_deref());
        let mut ended = true;
        for (token, hint) in [
            (&companion.refresh_token, "refresh_token"),
            (&companion.access_token, "access_token"),
        ] {
            let answer = post_form(
                &http,
                &format!("{}/auth/api/oidc/revocation", companion.url),
                &companion.url,
                &[
                    ("token", token),
                    ("token_type_hint", hint),
                    ("client_id", CLIENT_ID),
                ],
            );
            ended &= answer.is_ok_and(|r| r.status() == 200);
        }
        ended
    }
}
