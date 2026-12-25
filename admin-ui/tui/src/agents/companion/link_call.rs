//! How [`Link`] carries a call: plain HTTPS with the companion's token,
//! refreshed once when the box answers 401.

use serde_json::Value;

use super::{http_for, unreachable, Companion, Link};
use crate::envelope::{Answer, Call, Transport};
use crate::http::Response;
use crate::problem::Result;

impl Link {
    /// One call with the companion's token. A JSON body goes as JSON, raw
    /// text as itself, and a destructive call names its tool.
    fn send(held: &Companion, call: &Call) -> Result<Response> {
        let body = match (call.body(), call.raw()) {
            (Value::Null, _) => None,
            (Value::String(text), true) => Some(text.clone()),
            (json, _) => Some(json.to_string()),
        };
        let confirm = call
            .confirm()
            .as_deref()
            .map(|name| ("X-Losos-Confirm", name));
        http_for(held.tls_pin.as_deref())
            .exchange(
                &call.method().to_ascii_uppercase(),
                &format!("{}{}", held.url, call.path()),
                &held.access_token,
                body.as_deref(),
                confirm.as_slice(),
            )
            .map_err(|e| unreachable(&held.url, e))
    }
}

impl Transport for Link {
    fn request(&self, method: &str, path: &str, body: Value) -> Result<Answer> {
        self.call(
            &Call::build()
                .method(method.into())
                .path(path.into())
                .body(body)
                .raw(false)
                .confirm(None)
                .done(),
        )
    }

    fn call(&self, call: &Call) -> Result<Answer> {
        let c = self.current(false)?;
        let mut r = Self::send(&c, call)?;
        if r.status() == 401 {
            let c = self.current(true)?;
            r = Self::send(&c, call)?;
        }
        let body = serde_json::from_str(r.body()).unwrap_or(Value::String(r.body().clone()));
        Ok(Answer::build()
            .status(r.status())
            .body(body)
            .sealed(false)
            .done())
    }
}
