//! Guests: people with no account on the box, let into one call by a link.
//!
//! A member asks for a link; the SFU opens the call to a fresh invite
//! ([`super::admit::Calls::invite`]) and asks the box's edge to make the
//! link (`POST /calls/guest-link` on the registrar). Only an official edge
//! makes one, on this box's own public name. The guest opens it, gives a
//! name, and joins on `/calls/guest/ws` with the invite; the invite lets
//! one guest at a time into that call and nothing else: no LosOS Login, no
//! chat, no other call.
//!
//! The link the edge makes carries the call and the invite. The inviting
//! browser adds a secret after the `#`, which no server sees, and hands
//! the same secret to the other members over Olm. The guest and each
//! member then agree on a key over the SFU with throwaway ECDH keys, each
//! side proving with the secret that it is who the link was for
//! (`admin-ui/app/src/calls/guests.ts`), and only then trade media keys.
//! The edge knows enough to knock on the call, never enough to hear it.

use crate::edge_call::EdgeCall;
use anyhow::Context;
use losos_calls_core::guest_link::GuestLink;
use losos_edge_graph::Who;
use std::path::PathBuf;
use std::time::Duration;

/// The edge this box tunnels through, as the SFU talks to it.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Edge {
    /// The registrar's URL, `https://register.<edge>`.
    registrar: String,
    /// The appliance id the box registers under.
    id: String,
    token_file: PathBuf,
    curl: PathBuf,
}

impl Edge {
    /// The link a guest opens for `invite` into `call`, as the edge made it.
    pub(crate) async fn link(&self, call: &str, invite: &str) -> anyhow::Result<String> {
        let token = tokio::fs::read_to_string(&self.token_file)
            .await
            .with_context(|| format!("reading {}", self.token_file.display()))?;
        let edge = EdgeCall::new(
            &self.curl,
            &self.registrar,
            Who::new(&self.id, token.trim()),
        );
        let body = serde_json::json!({ "call": call, "invite": invite });
        let asked = edge.run_async("POST", "/calls/guest-link", Some(body));
        let (status, answer) = tokio::time::timeout(Self::within(), asked)
            .await
            .context("the edge did not answer")??;
        let said = format!("{}\n{status}", String::from_utf8_lossy(&answer));
        GuestLink::new(call, invite)
            .read(&said, "")
            .map_err(anyhow::Error::msg)
    }

    /// Past this, curl is killed.
    fn within() -> Duration {
        Duration::from_secs(20)
    }
}

#[cfg(test)]
mod tests;
