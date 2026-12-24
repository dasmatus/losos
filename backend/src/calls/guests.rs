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

use crate::edge_call::{EdgeCall, Schemes};
use anyhow::{bail, Context};
use losos_edge_graph::Who;
use std::path::PathBuf;
use std::time::Duration;

/// The edge this box tunnels through, as the SFU talks to it.
pub struct Edge {
    /// The registrar's URL, `https://register.<edge>`.
    pub registrar: String,
    /// The appliance id the box registers under.
    pub id: String,
    pub token_file: PathBuf,
    pub curl: PathBuf,
}

const ASK_WITHIN: Duration = Duration::from_secs(20);

impl Edge {
    /// The link a guest opens for `invite` into `call`, as the edge made it.
    pub(crate) async fn link(&self, call: &str, invite: &str) -> anyhow::Result<String> {
        let token = tokio::fs::read_to_string(&self.token_file)
            .await
            .with_context(|| format!("reading {}", self.token_file.display()))?;
        let edge = EdgeCall {
            curl: &self.curl,
            url: &self.registrar,
            who: Who {
                appliance_id: &self.id,
                token: token.trim(),
            },
            schemes: Schemes::HttpsOrHttp,
            pin: None,
            timeout_secs: 15,
            max_reply: 64 * 1024,
        };
        let body = serde_json::json!({ "call": call, "invite": invite });
        let asked = edge.run_async("POST", "/calls/guest-link", Some(body));
        let (status, answer) = tokio::time::timeout(ASK_WITHIN, asked)
            .await
            .context("the edge did not answer")??;
        if status != 200 {
            let why = String::from_utf8_lossy(&answer);
            bail!("the edge answered {status} {}", why.trim());
        }
        let url = serde_json::from_slice::<serde_json::Value>(&answer)?
            .get("url")
            .and_then(|u| u.as_str())
            .map(str::to_owned)
            .context("the edge's answer has no url")?;
        check_link(&url, call, invite)?;
        Ok(url)
    }
}

/// A link is `https://<host>/calls/guest/?call=<call>&invite=<invite>`:
/// whatever the edge says, the page gets nothing else to hand out.
pub(crate) fn check_link(url: &str, call: &str, invite: &str) -> anyhow::Result<()> {
    let rest = url.strip_prefix("https://").context("not an https link")?;
    let (host, tail) = rest.split_once('/').context("no path")?;
    let host_ok = !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b));
    if !host_ok || tail != format!("calls/guest/?call={call}&invite={invite}") {
        bail!("an unexpected link: {url}");
    }
    Ok(())
}

#[cfg(test)]
mod tests;
