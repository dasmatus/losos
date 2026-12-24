//! LosOS Login's API, asked for the browser this page is for.

use super::{Forwarded, LoginAnswer};
use alloc::format;
use losos_plugin::{http, Config, Log};
use serde_json::Value;

impl LoginAnswer {
    pub(super) fn ask(
        method: &str,
        path: &str,
        forwarded: &Forwarded,
        session: Option<&str>,
        body: Option<&Value>,
    ) -> Option<LoginAnswer> {
        let base = Config::get("login")?;
        let mut req = http::Request::new(method, &format!("{base}/auth/api/{path}"))
            .header("x-forwarded-host", &forwarded.host)
            .header("x-forwarded-proto", &forwarded.proto)
            .header("x-forwarded-for", &forwarded.address)
            .header("accept", "application/json")
            .timeout_ms(15_000);
        if let Some(cookie) = session {
            req = req.header("cookie", &format!("losos_session={cookie}"));
        }
        if let Some(body) = body {
            req = req.json(body);
        }
        if method == "GET" && path.starts_with("authz/") {
            req = req
                .header("x-original-url", &format!("{}/basic/", forwarded.origin()))
                .header("x-original-method", "GET");
        }
        match req.fetch(256 * 1024) {
            Ok(answer) => Some(LoginAnswer {
                status: answer.status,
                json: serde_json::from_slice(&answer.body).unwrap_or(Value::Null),
                cookies: answer
                    .headers
                    .iter()
                    .filter(|(name, _)| name.eq_ignore_ascii_case("set-cookie"))
                    .map(|(_, value)| value.clone())
                    .collect(),
            }),
            Err(error) => {
                Log::warn(&format!("LosOS Login did not answer {path}: {error}"));
                None
            }
        }
    }
}
