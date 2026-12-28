//! A pinned host's session: every call signed by the person's key, sealed
//! to the host's, and the answer opened and checked.

use losos_access::{open_call, seal_call, AnswerError, Request, SeededKey, Unlocked};
use serde_json::Value;

use super::{call_url, new_nonce, unreachable, Answer, Transport, PGP_TYPE};
use crate::graph::Question;
use crate::http::{Http, HttpError, Trust};
use crate::problem::{Problem, Result};
use crate::tr;
use crate::vault::{HostKind, HostRecord};

/// A pinned host, the key that signs for it, and the connection to it.
pub struct Session {
    url: String,
    kind: HostKind,
    host_key: SeededKey,
    /// 40 hex, upper case: what goes into the envelope's `host`.
    host_fingerprint: String,
    token: String,
    user: Unlocked,
    http: Http,
    /// The box's edge address, tried when its own address cannot be
    /// reached at all, with a client that takes only a certificate the web
    /// trusts (`HostRecord::edge_url`).
    away: Option<(String, Http)>,
}

impl Session {
    /// # Errors
    /// When the host's key cannot be read.
    pub fn new(record: &HostRecord, user: Unlocked, http: Http) -> Result<Session> {
        let host_key = SeededKey::from_armored(record.public_key())
            .map_err(|_| Problem::new("losos::pin", tr!("tui.host.pinBroken")))?;
        if !crate::vault::same_fingerprint(host_key.fingerprint(), record.fingerprint()) {
            return Err(Problem::new("losos::pin", tr!("tui.host.pinBroken")));
        }
        Ok(Session {
            url: record.url().clone(),
            kind: record.kind(),
            host_fingerprint: host_key.fingerprint().clone(),
            host_key,
            token: record.token().clone(),
            user,
            http,
            away: record
                .edge_url()
                .clone()
                .filter(|_| record.kind() == HostKind::Box)
                .map(|url| (url, Http::new(Trust::Public))),
        })
    }

    /// # Errors
    /// When the request cannot be signed or encrypted.
    pub fn seal(
        &self,
        method: &str,
        path: &str,
        body: Value,
        ts: i64,
        nonce: &str,
    ) -> Result<String> {
        let request = Request::build()
            .v(1)
            .host(self.host_fingerprint.clone())
            .token(self.token.clone())
            .method(method.to_ascii_uppercase())
            .path(path.to_string())
            .ts(ts)
            .nonce(nonce.to_string())
            .body(body)
            .done();
        seal_call(&self.user, &self.host_key, &request)
            .map_err(|e| Problem::new("losos::seal", e.to_string()))
    }

    /// Open a sealed answer to the request that carried `nonce`.
    /// # Errors
    /// When the answer is not signed by the host or does not match `nonce`.
    pub fn open(&self, armored: &str, nonce: &str) -> Result<(u16, Value)> {
        let answer = open_call(&self.user, &self.host_key, armored.as_bytes()).map_err(|e| {
            let key = match e {
                AnswerError::NotForUs | AnswerError::BadSignature => "tui.envelope.badSignature",
                AnswerError::NotAnswer => "tui.envelope.notAnswer",
            };
            Problem::new("losos::envelope", crate::i18n::t(key))
        })?;
        if !answer.nonce().eq_ignore_ascii_case(nonce) {
            return Err(Problem::new(
                "losos::envelope",
                tr!("tui.envelope.wrongNonce"),
            ));
        }
        Ok((answer.status(), answer.into_body()))
    }
}

impl Transport for Session {
    /// A read-only access token may only GET, so a question that reads does.
    fn ask(&self, question: &Question) -> Result<Answer> {
        Question::answered(self.call(&question.fetched())?)
    }

    fn request(&self, method: &str, path: &str, body: Value) -> Result<Answer> {
        let mut nonce = new_nonce();
        let armored = self.seal(method, path, body.clone(), losos_access::now_secs(), &nonce)?;
        let _span = tracing::debug_span!("call", %method, %path).entered();
        let accept = format!("{PGP_TYPE}, application/json");
        let response =
            match self
                .http
                .post(&call_url(&self.url, self.kind), PGP_TYPE, &accept, &armored)
            {
                // Away from the box's network its own address leads nowhere,
                // and the call never left this computer, so it goes through
                // the edge instead, sealed again for its own nonce. Any other
                // failure (a timeout, a changed certificate) may have reached
                // the box, and stands.
                Err(HttpError::NoConnection(detail)) if self.away.is_some() => {
                    let (edge, http) = self.away.as_ref().expect("checked above");
                    tracing::info!(%detail, %edge, "the box is out of reach; through its edge");
                    nonce = new_nonce();
                    let armored =
                        self.seal(method, path, body, losos_access::now_secs(), &nonce)?;
                    http.post(&call_url(edge, self.kind), PGP_TYPE, &accept, &armored)
                        .map_err(|e| unreachable(edge, e))?
                }
                other => other.map_err(|e| unreachable(&self.url, e))?,
            };
        if response
            .content_type()
            .to_ascii_lowercase()
            .starts_with(PGP_TYPE)
        {
            let (status, body) = self.open(response.body(), &nonce)?;
            tracing::debug!(status, "sealed answer");
            return Ok(Answer {
                status,
                body,
                sealed: true,
            });
        }
        tracing::debug!(status = response.status(), "plain answer");
        // An HTML error page from a proxy: keep the text.
        let body =
            serde_json::from_str(response.body()).unwrap_or(Value::String(response.body().clone()));
        Ok(Answer {
            status: response.status(),
            body,
            sealed: false,
        })
    }
}
