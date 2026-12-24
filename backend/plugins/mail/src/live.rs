//! Stalwart over its loopback listener.

use super::{not_up, ACCOUNT_SECS, LOCKED, MASTER_USER, MAX_ANSWER, USING};
use crate::model::{odd, refuse, Refused, Server};
use crate::{base64, sieve};
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use losos_plugin::{http, Cache, Config, Fs, Request};
use serde_json::{json, Value};

/// Stalwart over its loopback listener.
pub(super) struct Live {
    url: String,
    user: String,
    secret: String,
    account: String,
}

impl Live {
    pub(super) fn open(req: &Request) -> Result<Live, Refused> {
        let url = Config::get("url").filter(|u| !u.is_empty());
        let file = Config::get("secretFile").filter(|f| !f.is_empty());
        let domain = Config::get("domain").filter(|d| !d.is_empty());
        let (Some(url), Some(file), Some(domain)) = (url, file, domain) else {
            return refuse(404, "there is no mail on this box");
        };
        let person = match req.caller.person() {
            Some(p) if p.groups.iter().any(|g| g == LOCKED) => {
                return refuse(403, "finish what LosOS Login asks of your account first")
            }
            Some(p) => p,
            None => {
                return refuse(
                    409,
                    "the spare key has no mailbox; sign in with LosOS Login to read mail",
                )
            }
        };
        let secret = Fs::read_string(&file)
            .map(|s| s.trim().to_string())
            .ok()
            .filter(|s| !s.is_empty())
            .ok_or_else(not_up)?;
        let mut live = Live {
            url: url.trim_end_matches('/').to_string(),
            user: format!("{}@{domain}%{MASTER_USER}", person.name),
            secret,
            account: String::new(),
        };
        let key = format!("account:{}", person.name);
        live.account = if let Some(a) = Cache::get(&key) {
            String::from_utf8_lossy(&a).into_owned()
        } else {
            let a = live.session()?;
            Cache::set(&key, a.as_bytes(), ACCOUNT_SECS);
            a
        };
        Ok(live)
    }

    fn request(&self, method: &str, path: &str) -> http::Request {
        let basic = base64::encode(format!("{}:{}", self.user, self.secret).as_bytes());
        http::Request::new(method, &format!("{}{path}", self.url))
            .header("authorization", &format!("Basic {basic}"))
            .timeout_ms(20_000)
    }

    fn fetch(req: &http::Request) -> Result<http::Response, Refused> {
        let resp = req.fetch(MAX_ANSWER).map_err(|e| Refused {
            detail: Some(format!("reaching the mail server: {e}")),
            ..not_up()
        })?;
        match resp.status {
            200..=299 => Ok(resp),
            // lososd makes the account on the person's first visit to Mail,
            // which every page that reaches these routes has made.
            401 => refuse(409, "open Mail once first; it makes your mailbox"),
            s => Err(odd(&format!("HTTP {s}: {}", resp.text()))),
        }
    }

    /// The person's mail account id.
    fn session(&self) -> Result<String, Refused> {
        let resp = Self::fetch(&self.request("GET", "/jmap/session"))?;
        let doc: Value = resp.json().ok_or_else(|| odd("session JSON"))?;
        doc.pointer("/primaryAccounts/urn:ietf:params:jmap:mail")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| odd("primaryAccounts"))
    }
}

impl Server for Live {
    fn account(&self) -> &str {
        &self.account
    }

    fn jmap(&mut self, calls: Vec<Value>) -> Result<Value, Refused> {
        let body = json!({ "using": USING, "methodCalls": calls });
        let resp = Self::fetch(&self.request("POST", "/jmap/").json(&body))?;
        resp.json().ok_or_else(|| odd("JMAP JSON"))
    }

    fn upload(&mut self, bytes: &[u8], kind: &str) -> Result<String, Refused> {
        let path = format!("/jmap/upload/{}/", self.account);
        let req = self
            .request("POST", &path)
            .header("content-type", kind)
            .body(bytes.to_vec());
        let resp = Self::fetch(&req)?;
        let doc: Value = resp.json().ok_or_else(|| odd("upload JSON"))?;
        doc.get("blobId")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| odd("upload blobId"))
    }

    fn download(&mut self, blob: &str) -> Result<Vec<u8>, Refused> {
        if !sieve::is_id(blob) {
            return Err(odd("a blob id that is not one"));
        }
        let path = format!(
            "/jmap/download/{}/{blob}/{}.sieve?accept=application/sieve",
            self.account,
            sieve::SCRIPT_NAME
        );
        Ok(Self::fetch(&self.request("GET", &path))?.body)
    }
}
