//! A box made of fixtures, which answers for lososd and LosOS Login.

use crate::host::{Answer, Direct, Forwarded, Host, LoginAnswer};
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Default, losos_fields::Fields)]
#[fields(
    get(answers, calls, login, logins, direct, asked, from),
    set(key, state, login_after),
    edit(answers, login, direct)
)]
pub(crate) struct Fake {
    answers: HashMap<String, Answer>,
    calls: Vec<(String, String, Vec<u8>)>,
    login: HashMap<String, LoginAnswer>,
    logins: Vec<(String, Option<String>, Option<Value>)>,
    key: Option<String>,
    files: bool,
    /// lososd's routes asked past the caller, `POST /api/…`, by the key.
    direct: HashMap<String, Answer>,
    asked: Vec<(String, Option<String>, Option<Value>)>,
    /// The address the last call that named one was made from.
    from: Option<Forwarded>,
    state: Option<Value>,
    /// LosOS Login answers from this many pauses on.
    login_after: u32,
}

impl Fake {
    pub(crate) fn owner() -> Fake {
        let mut f = Fake {
            files: true,
            ..Fake::default()
        };
        f.set("/api/me", json!({"name": "matus", "displayName": "Matus", "admin": true, "standalone": true, "sections": []}));
        f.set(
            "/api/settings",
            json!({
                "sharingMyStorage": false, "hostName": "losos", "gpuEnable": false,
                "proxyEnable": true, "clusterEnable": false, "shareCompute": false,
                "computeWindowStart": "23:00", "computeWindowEnd": "07:00",
                "hardeningMalloc": false,
                "hardeningNosmt": false, "hardeningUsbguard": false
            }),
        );
        f.set(
            "/api/options",
            json!({"options": [{"name": "cloud.trashDays", "set": "30"}], "stray": []}),
        );
        f.set(
            "/api/status",
            json!({"state": "idle", "progress": 0, "message": ""}),
        );
        f.set("/api/storage", json!({"totalBytes": 100_000_000_000u64, "usedBytes": 25_000_000_000u64, "reserveBytes": 8_000_000_000u64}));
        f.set("/api/apply", json!({"job": "j1"}));
        f
    }

    pub(crate) fn set(&mut self, path: &str, json: Value) {
        self.answers
            .insert(path.to_string(), Answer::new(200, json));
    }

    pub(crate) fn posted(&self, path: &str) -> Option<String> {
        self.calls
            .iter()
            .find(|(m, p, _)| m == "POST" && p == path)
            .map(|(_, _, b)| String::from_utf8_lossy(b).into_owned())
    }
}

impl Host for Fake {
    fn call(&mut self, method: &str, path: &str, _ct: Option<&str>, body: &[u8]) -> Answer {
        self.calls
            .push((method.to_string(), path.to_string(), body.to_vec()));
        self.answers
            .get(path)
            .cloned()
            .unwrap_or(Answer::new(404, Value::Null))
    }

    fn login(
        &mut self,
        method: &str,
        path: &str,
        _f: &Forwarded,
        session: Option<&str>,
        body: Option<&Value>,
    ) -> Option<LoginAnswer> {
        self.logins.push((
            format!("{method} {path}"),
            session.map(str::to_string),
            body.cloned(),
        ));
        if self.login_after > 0 {
            return None;
        }
        self.login.get(path).cloned()
    }

    fn direct(&mut self, ask: &Direct<'_>) -> Answer {
        let route = format!("{} {}", ask.method(), ask.path());
        let key = ask.key().map(str::to_string);
        self.from = ask.from().cloned().or(self.from.take());
        self.asked.push((route.clone(), key, ask.body().cloned()));
        self.direct
            .get(&route)
            .cloned()
            .unwrap_or(Answer::new(404, Value::Null))
    }

    fn setup_state(&mut self) -> Option<Value> {
        self.state.clone()
    }

    fn pause(&mut self, _ms: u32) {
        self.login_after = self.login_after.saturating_sub(1);
    }

    fn key_opens(&mut self, key: &str) -> bool {
        self.key.as_deref() == Some(key)
    }

    fn ui_file(&mut self, path: &str) -> Option<Vec<u8>> {
        match path {
            "index.html" => Some(br#"<link rel="stylesheet" href="/assets/index-AB.css"><link rel="icon" href="/assets/losos-1.png">"#.to_vec()),
            "basic/setup.html" => Some(br#"<link rel="stylesheet" href="/assets/setup-CD.css">"#.to_vec()),
            "basic/messages.en.json" => Some(
                serde_json::to_vec(&json!({
                    "settings.applyBar.pending": {"one": "{count} change not applied yet", "other": "{count} changes not applied yet"},
                    "home.header.answering": "Answering",
                    "settings.panes.hardware.label": "Hardware",
                }))
                .unwrap(),
            ),
            _ => None,
        }
    }

    fn apps_running(&mut self) -> (bool, bool) {
        (self.files, false)
    }
}
