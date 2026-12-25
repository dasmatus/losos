//! The calls to other servers. The documents, the signatures and which
//! addresses may be called are `losos-forum-core`'s; keys are fetched over
//! https from public addresses only, with curl pinned by `--resolve`, so a
//! stranger cannot make the box call into its own LAN.

use losos_forum_core::activitypub::Call;
use losos_forum_core::error::{Error, Result};
use serde_json::Value;
use std::io::Write;
use std::net::{IpAddr, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::time::Duration;

/// How the box reaches other servers. Tests replace it.
pub trait Net: Send + Sync {
    /// `GET url` asking for `ActivityPub` JSON.
    /// # Errors
    /// When the work it names fails; the error says why.
    fn fetch(&self, url: &str) -> Result<Value>;
    /// `POST body` to `url` with `headers`; Ok when the server took it.
    /// # Errors
    /// When the work it names fails; the error says why.
    fn post(&self, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<()>;
}

/// curl, pinned to an address the box may call. `allow_private` is for the
/// VM tests' own private network.
pub struct Curl {
    pub allow_private: bool,
    pub timeout: Duration,
}

impl Curl {
    /// The call `url` asks for and the address its name resolves to.
    fn target(&self, url: &str) -> Result<(Call, IpAddr)> {
        let call = Call::to(url, self.allow_private)?;
        let found = call
            .server()
            .to_socket_addrs()
            .map_err(|_| call.unresolved())?;
        let ip = call.pick(found.map(|address| address.ip()))?;
        Ok((call, ip))
    }
}

impl Net for Curl {
    fn fetch(&self, url: &str) -> Result<Value> {
        let (call, ip) = self.target(url)?;
        let out = Command::new("curl")
            .args(call.fetch(ip, self.timeout.as_secs()))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| Error::Store(format!("curl: {e}")))?;
        call.document(out.status.success(), &out.stdout, &out.stderr)
    }

    fn post(&self, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<()> {
        let (call, ip) = self.target(url)?;
        let mut child = Command::new("curl")
            .args(call.post(ip, self.timeout.as_secs(), headers))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Error::Store(format!("curl: {e}")))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(body)
                .map_err(|e| Error::Store(e.to_string()))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| Error::Store(e.to_string()))?;
        call.taken(out.status.success(), &out.stderr)
    }
}

#[test]
fn curl_is_not_pointed_at_the_lan() {
    let curl = Curl {
        allow_private: false,
        timeout: Duration::from_secs(1),
    };
    assert!(curl.target("http://example.com/").is_err());
    assert!(curl.target("https://127.0.0.1/").is_err());
}
