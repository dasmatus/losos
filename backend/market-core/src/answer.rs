//! How a registrar's answer is read: a reply, a market that is not offered
//! here, a refusal the owner can act on, or a fault for the journal.

// A registrar that answers 503 (the edge runs no market) or 403 (this box was
// not cleared for it) is not an error but the common case, and the screen
// says "not offered here". So does a box with no registrar at all.
//
// A refusal the owner can act on, such as "set a payout address before
// listing", is passed through in the registrar's own words as [`Refused`].
// Anything else is a failure whose detail goes to the journal only.

use alloc::string::{String, ToString};

use serde_json::{json, Value};

use crate::Op;

/// An answer the owner can act on, passed through to the browser.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(get, new)]
#[error("{message}")]
pub struct Refused {
    /// 400 or 409; 402 or 429 from the AI routes (the balance or the hourly
    /// limit cannot cover a request, a request already runs on the meter),
    /// and 503 while a model loads. Never 404, which the SPA reads as
    /// "route not served".
    status: u16,
    message: String,
}

impl Refused {
    /// The registrar's own sentence, if it is a short printable one.
    #[must_use]
    pub fn public_message(body: &str) -> String {
        let text = body.trim();
        let text = serde_json::from_str::<Value>(text)
            .ok()
            .and_then(|v| v.get("error").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_else(|| text.to_string());
        // Longer than 200 characters is no sentence for the browser.
        if text.is_empty() || text.chars().count() > 200 || text.chars().any(char::is_control) {
            Self::unsaid().to_string()
        } else {
            text
        }
    }

    /// What the owner reads when the registrar's words are not relayed.
    fn unsaid() -> &'static str {
        "the market refused the request"
    }
}

/// What the registrar said.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The market is not offered to this box, or this box has no registrar.
    Unavailable,
    Reply(Value),
}

impl Outcome {
    /// Read a registrar response.
    ///
    /// # Errors
    /// [`Refused`] for a 4xx the owner can act on; any other error is a fault
    /// (a rejected token, a 5xx, a body that is not JSON), for the journal.
    pub fn classify(status: u16, body: &str) -> anyhow::Result<Self> {
        match status {
            200..=299 => {
                if body.trim().is_empty() {
                    return Ok(Self::Reply(json!({})));
                }
                let reply = serde_json::from_str(body).map_err(|_| {
                    anyhow::anyhow!("the registrar answered {status} with non-JSON")
                })?;
                Ok(Self::Reply(reply))
            }
            // 503: the edge runs no market. 403: it does, but not for this box.
            403 | 503 => Ok(Self::Unavailable),
            400 | 402 | 404 | 409 | 422 | 429 => Err(Refused {
                status: match status {
                    402 | 409 | 429 => status,
                    _ => 400,
                },
                message: Refused::public_message(body),
            }
            .into()),
            401 => anyhow::bail!("the registrar rejected this appliance's proxy token"),
            _ => anyhow::bail!("the registrar answered {status}"),
        }
    }

    /// The registrar's sentence for an edge that runs no market, or no models
    /// (`MarketError::Unconfigured` in edge/registrar/src/market.rs).
    fn unconfigured() -> &'static str {
        "market not configured on this edge"
    }
}

impl Op {
    /// Read the registrar's answer to this operation.
    ///
    /// # Errors
    /// As [`Outcome::classify`]. On an AI route a 503 that names a reason, such as a model
    /// still loading, is a [`Refused`] the owner can wait out.
    pub fn classify(&self, status: u16, body: &str) -> anyhow::Result<Outcome> {
        if status == 503 && self.is_llm() {
            let message = Refused::public_message(body);
            if message != Outcome::unconfigured() && message != Refused::unsaid() {
                return Err(Refused { status, message }.into());
            }
        }
        Outcome::classify(status, body)
    }
}
