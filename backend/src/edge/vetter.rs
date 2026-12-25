//! Edge gateways that prove what they run. A box trusts one with trading only
//! when its TPM proves a published image under its owner's signed passport,
//! paying the LosOS share, with nothing changed since it booted. The checks are
//! losos-access's (backend/access/src/gateway/check.rs), the gateway's half
//! edge/registrar/src/gateway.rs.

use crate::edge::{DisabledGateway, Gateway, Ledger, Wait};
pub use losos_access::gateway::check::Anchors;
use losos_access::gateway::check::{self as gwcheck, AttestAnswer, Hello, Refusal};
use std::collections::HashMap;

/// The two requests, as the I/O layer makes them.
pub trait Wire {
    /// `GET {url}/passport?nonce={nonce}`: the body, or `None` on a 404 (the
    /// edge has no passport to show).
    ///
    /// # Errors
    /// The request failed: the edge is not judged this time.
    fn hello(&self, url: &str, nonce: &str) -> Result<Option<String>, String>;

    /// `POST {url}/passport/attest` with `body`, over a connection whose
    /// TLS key is `tls_key` ([`losos_access::gateway::pin`]) and no other.
    ///
    /// # Errors
    /// The request failed, the key was another, or the edge refused.
    fn attest(&self, url: &str, body: &str, tls_key: &str) -> Result<String, String>;
}

/// The box's edge gateway checks across scans: what it trusts (`anchors`,
/// `None` when it ships none, and then no edge is asked anything), what it
/// disabled, and whom it trusted lately.
#[derive(losos_fields::Fields)]
#[fields(get(ledger))]
pub struct Vetter {
    anchors: Option<Anchors>,
    ledger: Ledger,
    trusted: HashMap<String, (Gateway, u64)>,
}

impl Vetter {
    #[must_use]
    pub fn new(anchors: Option<Anchors>, ledger: Ledger) -> Self {
        Vetter {
            anchors,
            ledger,
            trusted: HashMap::new(),
        }
    }

    /// Check the edge at `url`. Returns what to show, and whether the ledger
    /// changed, which the caller then writes down.
    pub fn vet(
        &mut self,
        url: &str,
        wire: &impl Wire,
        nonce: &str,
        now: u64,
        rng: &mut impl rand::CryptoRng,
    ) -> (Option<Gateway>, bool) {
        if let Some(d) = self.ledger.find(url, None, None) {
            return (Some(d.into()), false);
        }
        let Some(anchors) = &self.anchors else {
            return (None, false);
        };
        if let Some((g, at)) = self.trusted.get(url) {
            if now.saturating_sub(*at) < Wait::Trust.secs() {
                return (Some(g.clone()), false);
            }
        }
        self.trusted.remove(url);

        let body = match wire.hello(url, nonce) {
            Ok(Some(body)) => body,
            Ok(None) => return (None, false),
            Err(e) => {
                tracing::info!(url, error = %e, "the gateway's passport could not be fetched");
                return (None, false);
            }
        };
        let refused = |r: &Refusal| Gateway::Refused {
            code: r.code().to_string(),
            reason: r.to_string(),
        };
        let hello: Hello = match serde_json::from_str(&body) {
            Ok(h) => h,
            Err(e) => return (Some(refused(&Refusal::Malformed(e.to_string()))), false),
        };
        let intro = match gwcheck::introduce(
            url,
            nonce,
            &hello,
            anchors,
            i64::try_from(now).unwrap_or(i64::MAX),
        ) {
            Ok(i) => i,
            Err(r) => return (Some(refused(&r)), false),
        };
        if let Some(d) =
            self.ledger
                .find(url, Some(intro.ek_id()), Some(intro.owner().fingerprint()))
        {
            return (Some(d.into()), false);
        }
        let (challenge, req) = match gwcheck::challenge(&intro, nonce, rng) {
            Ok(c) => c,
            Err(r) => return (Some(refused(&r)), false),
        };
        let req = serde_json::to_string(&req).unwrap_or_default();
        let answer: AttestAnswer = match wire
            .attest(url, &req, intro.tls_key())
            .and_then(|b| serde_json::from_str(&b).map_err(|e| e.to_string()))
        {
            Ok(a) => a,
            Err(e) => {
                tracing::info!(url, error = %e, "the gateway did not attest");
                return (None, false);
            }
        };
        match gwcheck::judge(
            &intro,
            nonce,
            &challenge,
            &answer,
            hello.tpm().ak_public(),
            anchors,
        ) {
            Ok(verdict) => {
                let g = Gateway::Trusted {
                    owner: intro.owner().user_id().clone(),
                    fingerprint: intro.owner().fingerprint().clone(),
                    image: verdict.image().clone(),
                    tls_key: intro.tls_key().clone(),
                };
                self.trusted.insert(url.to_string(), (g.clone(), now));
                (Some(g), false)
            }
            Err(r) if r.tampered() => {
                tracing::warn!(url, reason = %r, "the gateway is tampered with; disabled on this box");
                let d = DisabledGateway::build()
                    .url(url.to_string())
                    .ek_id(intro.ek_id().clone())
                    .fingerprint(intro.owner().fingerprint().clone())
                    .code(r.code().to_string())
                    .reason(r.to_string())
                    .since(now)
                    .done();
                let g = Gateway::from(&d);
                self.ledger.disabled_mut().push(d);
                (Some(g), true)
            }
            Err(r) => (Some(refused(&r)), false),
        }
    }
}

#[cfg(test)]
mod tests;
