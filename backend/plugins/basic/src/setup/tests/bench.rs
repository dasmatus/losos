//! The browser and the box the walks are made with.

use crate::handle_with;
use crate::host::{Answer, LoginAnswer};
use crate::tests::fake::Fake;
use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};
use losos_plugin::{Caller, Principal, Request, Response};
use serde_json::{json, Value};

/// A browser that keeps the setup's cookies, and nginx in front of the box.
#[derive(losos_fields::Fields)]
#[fields(get(cookies), set(named, cookies), edit(cookies))]
pub(super) struct Browser {
    proto: &'static str,
    /// What the page names itself, whatever address it was asked at.
    named: &'static str,
    cookies: Vec<(String, String)>,
}

impl Browser {
    pub(super) fn on(proto: &'static str) -> Browser {
        Browser {
            proto,
            named: "losos.local",
            cookies: Vec::new(),
        }
    }

    pub(super) fn cookie(&self, name: &str) -> Option<&str> {
        let found = self.cookies.iter().find(|(kept, _)| kept == name)?;
        Some(&found.1)
    }

    pub(super) fn keep(&mut self, resp: &Response) {
        for (_, cookie) in resp.headers.iter().filter(|(name, _)| name == "set-cookie") {
            let (name, value) = cookie
                .split(';')
                .next()
                .and_then(|pair| pair.split_once('='))
                .expect("a cookie");
            self.cookies.retain(|(kept, _)| kept != name);
            if !value.is_empty() {
                self.cookies.push((name.to_string(), value.to_string()));
            }
        }
    }

    pub(super) fn send(
        &mut self,
        fake: &mut Fake,
        method: &str,
        address: &str,
        body: &str,
    ) -> Response {
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let path = path.replacen("/basic", "/api/basic", 1);
        let mut headers = vec![
            ("x-forwarded-proto".to_string(), self.proto.to_string()),
            ("x-forwarded-host".to_string(), "losos.local".to_string()),
            ("x-losos-basic-host".to_string(), self.named.to_string()),
            ("sec-fetch-site".to_string(), "same-origin".to_string()),
        ];
        for (header, cookie) in [
            ("x-losos-basic-setup", "losos_basic_setup"),
            ("x-losos-basic-spare", "losos_spare"),
            ("x-losos-basic-flash", "losos_basic_flash"),
            ("x-losos-login-session", "losos_session"),
        ] {
            if let Some(value) = self.cookie(cookie) {
                headers.push((header.to_string(), value.to_string()));
            }
        }
        let request = Request {
            method: method.to_string(),
            route: path.clone(),
            path,
            query: query.to_string(),
            headers,
            body: body.as_bytes().to_vec(),
            params: Vec::new(),
            caller: Caller {
                principal: Principal::Anonymous,
                remote: "192.168.1.20".into(),
                section: "public".into(),
            },
        };
        let resp = handle_with(fake, &request, 1_798_012_800);
        self.keep(&resp);
        resp
    }

    pub(super) fn get(&mut self, fake: &mut Fake, address: &str) -> String {
        let resp = self.send(fake, "GET", address, "");
        assert_eq!(resp.status, 200, "{address}");
        String::from_utf8(resp.body).expect("text")
    }

    /// Where a request is sent on to.
    pub(super) fn sent(
        &mut self,
        fake: &mut Fake,
        method: &str,
        address: &str,
        body: &str,
    ) -> String {
        let resp = self.send(fake, method, address, body);
        let to = resp.headers.iter().find(|(name, _)| name == "location");
        to.map_or_else(|| format!("{}", resp.status), |(_, to)| to.clone())
    }
}

pub(super) struct Bench;

impl Bench {
    pub(super) fn form() -> &'static str {
        "do=password&username=Matus&new-password=Correct-Horse-9&confirm-password=Correct-Horse-9"
    }

    pub(super) fn key() -> String {
        "ab".repeat(32)
    }

    pub(super) fn ok(json: Value) -> Answer {
        Answer::new(200, json)
    }

    pub(super) fn put(fake: &mut Fake, route: &str, json: Value) {
        fake.direct_mut().insert(route.to_string(), Self::ok(json));
    }

    /// A box out of the carton, LosOS Login up once it is claimed.
    pub(super) fn fresh() -> Fake {
        let mut fake = Fake::owner();
        fake.set_state(Some(json!({
            "hostName": "losos", "fqdn": "losos.local", "tls": true,
            "certificate": {
                "url": "/setup/losos.crt", "fingerprint": "AA:BB",
                "expires": "2027-03-01T00:00:00Z"
            }
        })));
        let unclaimed = json!({"claimed": false, "ready": true});
        Self::put(&mut fake, "GET /api/setup/claim", unclaimed);
        let claim = json!({"user": "notshared", "name": "matus", "token": Self::key()});
        Self::put(&mut fake, "POST /api/setup/claim", claim);
        Self::put(&mut fake, "GET /api/me", json!({"standalone": true}));
        for path in ["health", "authz/auth-request", "firstfactor"] {
            let answer = LoginAnswer::build()
                .status(200)
                .json(Value::Null)
                .cookies(if path == "firstfactor" {
                    vec!["losos_session=s1; Path=/; Secure; HttpOnly".to_string()]
                } else {
                    Vec::new()
                })
                .done();
            fake.login_mut().insert(path.to_string(), answer);
        }
        fake
    }
}
