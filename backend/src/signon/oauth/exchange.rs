//! Token exchange (RFC 8693): a program signed in as one client gets the
//! tokens of another without asking the person again. `losos agents
//! install` signs the companion in this way, with the terminal's token.
//! Only the clients a client vouches for in the clients file may do it.

use super::clients::{Client, GrantType};
use super::codes::Opaque;
use super::problem::Problem;
use super::token_rows::TokenRow;
use super::{Holding, Issued, Oauth};

impl Oauth {
    /// The live access `token` issued at `host` to someone who may still
    /// hold one, and the client it was issued to.
    pub(super) fn live_access(
        &self,
        token: &str,
        host: &str,
        now: u64,
    ) -> Result<(TokenRow, &Client), Problem> {
        if !token.starts_with(Opaque::Access.prefix()) {
            return Err(Problem::InvalidGrant);
        }
        let row = self
            .grants
            .token(&Opaque::digest(token))
            .map_err(|e| Problem::logged(&e))?
            .filter(|row| {
                row.kind() == Opaque::Access
                    && now < row.expires()
                    && row.host().eq_ignore_ascii_case(host)
                    && self.still_held(row)
            })
            .ok_or(Problem::InvalidGrant)?;
        let client = self
            .clients
            .get(row.client())
            .ok_or(Problem::InvalidGrant)?;
        Ok((row, client))
    }

    /// Tokens for `client_id`, for the person whose access token `subject`
    /// belongs to a client that vouches for it.
    ///
    /// # Errors
    /// `unauthorized_client`, or `invalid_grant` for any other token.
    pub fn exchange(
        &self,
        client_id: &str,
        subject: &str,
        host: &str,
        now: u64,
    ) -> Result<Issued, Problem> {
        let client = self.public_client(client_id, GrantType::Exchange)?;
        let (row, from) = self.live_access(subject, host, now)?;
        if !from.vouches_for().contains(client.id()) {
            return Err(Problem::InvalidGrant);
        }
        let holding = Holding {
            name: row.name(),
            level: row.level(),
            scope: &client.scopes().join(" "),
            host: row.host(),
        };
        let issued = self.mint(client, &holding, now, None)?;
        tracing::info!(target: "audit", event = "client-vouched", name = %row.name(), client = %client.id(), by = %from.id());
        Ok(issued)
    }
}
