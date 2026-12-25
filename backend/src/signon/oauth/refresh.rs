//! Handing out a pair of tokens, and trading a refresh token for the next
//! pair. A refresh token counts once: showing a used one again ends the
//! whole grant, since only a copy could have been shown.

use super::clients::{Client, GrantType};
use super::codes::Opaque;
use super::problem::Problem;
use super::token_rows::Pair;
use super::{Holding, Issued, Oauth};
use crate::ring_crypto::RingCrypto;

impl Oauth {
    /// A new access token for `holding`, and a refresh token when the client
    /// refreshes and `offline_access` was granted. With `rotating`, the
    /// grant id and the refresh token's digest it replaces.
    pub(crate) fn mint(
        &self,
        client: &Client,
        holding: &Holding<'_>,
        now: u64,
        rotating: Option<(&str, &str)>,
    ) -> Result<Issued, Problem> {
        let fresh = |kind: Opaque| kind.fresh(&RingCrypto).map_err(|e| Problem::logged(&e));
        let access = fresh(Opaque::Access)?;
        let refreshes = client.allows(GrantType::RefreshToken)
            && holding
                .scope
                .split(' ')
                .any(|granted| granted == "offline_access");
        let refresh = if refreshes {
            Some(fresh(Opaque::Refresh)?)
        } else {
            None
        };
        let grant_id = match rotating {
            Some((grant_id, _)) => grant_id.to_owned(),
            None => Opaque::digest(&fresh(Opaque::Device)?),
        };
        let pair = Pair::build()
            .grant_id(grant_id.clone())
            .client(client.id().clone())
            .name(holding.name.to_owned())
            .scope(holding.scope.to_owned())
            .host(holding.host.to_owned())
            .level(holding.level)
            .issued(now)
            .access((Opaque::digest(&access), now + client.access_seconds()))
            .refresh(
                refresh
                    .as_deref()
                    .map(|token| (Opaque::digest(token), now + client.refresh_seconds())),
            )
            .done();
        let kept = self
            .grants
            .issue(&pair, rotating.map(|(_, old)| old))
            .map_err(|e| Problem::logged(&e))?;
        if !kept {
            self.end_reused(&grant_id, holding.name);
            return Err(Problem::InvalidGrant);
        }
        Ok(Issued {
            access_token: access,
            refresh_token: refresh,
            expires_in: client.access_seconds(),
            scope: holding.scope.to_owned(),
        })
    }

    fn end_reused(&self, grant_id: &str, name: &str) {
        tracing::warn!(target: "audit", event = "refresh-reused", name, "a used refresh token came back; the grant ends");
        if let Err(e) = self.grants.end_grant(grant_id) {
            tracing::error!(error = %e, "ending a grant");
        }
    }

    /// Trade `refresh_token` of `client_id` for a new pair at `now`.
    ///
    /// # Errors
    /// `invalid_grant` for an unknown, expired, used or foreign token, or
    /// for a person who may no longer hold one.
    pub fn refresh(
        &self,
        client_id: &str,
        refresh_token: &str,
        now: u64,
    ) -> Result<Issued, Problem> {
        let client = self.public_client(client_id, GrantType::RefreshToken)?;
        let digest = Opaque::digest(refresh_token);
        let row = self
            .grants
            .token(&digest)
            .map_err(|e| Problem::logged(&e))?;
        let Some(row) =
            row.filter(|row| row.kind() == Opaque::Refresh && *row.client() == *client.id())
        else {
            return Err(Problem::InvalidGrant);
        };
        if row.used() {
            self.end_reused(row.grant_id(), row.name());
            return Err(Problem::InvalidGrant);
        }
        if now >= row.expires() || !self.still_held(&row) {
            self.grants
                .end_grant(row.grant_id())
                .map_err(|e| Problem::logged(&e))?;
            return Err(Problem::InvalidGrant);
        }
        let holding = Holding {
            name: row.name(),
            level: row.level(),
            scope: row.scope(),
            host: row.host(),
        };
        self.mint(client, &holding, now, Some((row.grant_id(), &digest)))
    }
}
