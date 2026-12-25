//! A sign-in kept alive, passed on and ended: the refresh grant, the token
//! exchange, and revoking both tokens at logout.

use super::{granted, post_form, Granted, OauthError};
use crate::http::Http;

impl Granted {
    /// A new pair from `refresh_token`. `LosOS` Login rotates it.
    /// # Errors
    /// When the token is refused or `LosOS` Login cannot be reached.
    pub fn refresh(
        http: &Http,
        url: &str,
        client_id: &str,
        refresh_token: &str,
        now: i64,
    ) -> Result<Granted, OauthError> {
        let r = post_form(
            http,
            &format!("{url}/auth/api/oidc/token"),
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
                ("client_id", client_id),
            ],
        )?;
        if r.status() != 200 {
            return Err(OauthError::Refresh);
        }
        granted(r.body(), now, Some(refresh_token))
    }

    /// `client_id`'s own pair for the person `access` belongs to, when its
    /// client vouches for that one (RFC 8693). Nobody is asked.
    /// # Errors
    /// When the box refuses, as an older one does, or cannot be reached.
    pub fn exchange(
        http: &Http,
        url: &str,
        client_id: &str,
        access: &str,
        now: i64,
    ) -> Result<Granted, OauthError> {
        let r = post_form(
            http,
            &format!("{url}/auth/api/oidc/token"),
            &[
                (
                    "grant_type",
                    "urn:ietf:params:oauth:grant-type:token-exchange",
                ),
                ("subject_token", access),
                (
                    "subject_token_type",
                    "urn:ietf:params:oauth:token-type:access_token",
                ),
                ("client_id", client_id),
            ],
        )?;
        if r.status() != 200 {
            return Err(OauthError::Refused(r.status()));
        }
        granted(r.body(), now, None)
    }

    /// Hand both tokens back (RFC 7009). False when `LosOS` Login did not answer.
    #[must_use]
    pub fn revoke(
        http: &Http,
        url: &str,
        client_id: &str,
        access: &str,
        refresh_token: &str,
    ) -> bool {
        let mut ended = true;
        for (token, hint) in [(refresh_token, "refresh_token"), (access, "access_token")] {
            let answer = post_form(
                http,
                &format!("{url}/auth/api/oidc/revocation"),
                &[
                    ("token", token),
                    ("token_type_hint", hint),
                    ("client_id", client_id),
                ],
            );
            ended &= answer.is_ok_and(|r| r.status() == 200);
        }
        ended
    }
}
