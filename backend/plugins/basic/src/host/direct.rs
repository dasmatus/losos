//! A request to lososd as someone else than the page's caller: the first
//! run claims the box as nobody, then acts with the spare key it was given.

use super::{Answer, Forwarded};
use alloc::format;
use losos_plugin::{http, Config, Log};
use serde_json::Value;

/// One such request.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(get, with(method, path, key), build)]
pub struct Direct<'a> {
    method: &'a str,
    path: &'a str,
    /// The spare key, when it is asked with it.
    key: Option<&'a str>,
    /// Whose browser this is for: lososd checks the claim's `Host` and
    /// `Origin` itself, so it is given the browser's own.
    from: Option<&'a Forwarded>,
    body: Option<&'a Value>,
}

/// How long a claim may take: it makes the owner's account.
enum Patience {
    Ms = 45_000,
}

impl Direct<'_> {
    /// Ask lososd on the box itself.
    pub(super) fn send(&self) -> Answer {
        let base = Config::get_or("api", "http://127.0.0.1:8082");
        let mut request = http::Request::new(self.method, &format!("{base}{}", self.path))
            .timeout_ms(Patience::Ms as u32);
        if let Some(key) = self.key {
            request = request.header("authorization", &format!("Bearer {key}"));
        }
        if let Some(from) = self.from {
            request = request
                .header("host", &from.host)
                .header("origin", &from.origin())
                .header("x-real-ip", &from.address);
        }
        if let Some(body) = self.body {
            request = request.json(body);
        }
        match request.fetch(4 * 1024 * 1024) {
            Ok(answer) => Answer {
                status: answer.status,
                json: serde_json::from_slice(&answer.body).unwrap_or(Value::Null),
            },
            Err(error) => {
                Log::warn(&format!("{} did not answer: {error}", self.path));
                Answer {
                    status: 502,
                    json: Value::Null,
                }
            }
        }
    }
}
