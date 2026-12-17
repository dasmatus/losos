//! A sign-in kept alive and ended: the refresh grant, and revoking both
//! tokens at logout.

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
        if r.status != 200 {
            return Err(OauthError::Refresh);
        }
        granted(&r.body, now, Some(refresh_token))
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
            ended &= answer.is_ok_and(|r| r.status == 200);
        }
        ended
    }
}
