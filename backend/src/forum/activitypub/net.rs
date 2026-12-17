use super::{
    Command, Document, Duration, Error, IpAddr, Result, Stdio, ToSocketAddrs, Value, Vocabulary,
    Write,
};

// ── other servers ─────────────────────────────────────────────────────────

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

/// curl, pinned to an address checked with [`public_ip`]. `allow_private`
/// is for the VM tests' own private network.
pub struct Curl {
    pub allow_private: bool,
    pub timeout: Duration,
}

impl Curl {
    pub(super) fn target(&self, url: &str) -> Result<(String, Vec<String>)> {
        let parsed = url::Url::parse(url).map_err(|_| Error::Invalid("not an address".into()))?;
        if parsed.scheme() != "https" && !(self.allow_private && parsed.scheme() == "http") {
            return Err(Error::Invalid("only https addresses".into()));
        }
        let host = parsed
            .host_str()
            .ok_or_else(|| Error::Invalid("no host".into()))?
            .to_string();
        let port = parsed.port_or_known_default().unwrap_or(443);
        let ip = (host.trim_matches(['[', ']']), port)
            .to_socket_addrs()
            .map_err(|_| Error::Invalid(format!("{host} does not resolve")))?
            .map(|a| a.ip())
            .find(|ip| self.allow_private || Addresses::public_ip(*ip))
            .ok_or_else(|| Error::Invalid(format!("{host} is not a public address")))?;
        let ip = match ip {
            IpAddr::V6(v6) => format!("[{v6}]"),
            IpAddr::V4(v4) => v4.to_string(),
        };
        let args = vec![
            "--silent".into(),
            "--show-error".into(),
            "--fail".into(),
            "--max-time".into(),
            self.timeout.as_secs().max(1).to_string(),
            "--max-filesize".into(),
            Document::Largest.bytes().to_string(),
            "--proto".into(),
            if self.allow_private {
                "=https,http".into()
            } else {
                "=https".into()
            },
            "--max-redirs".into(),
            "0".into(),
            "--resolve".into(),
            format!("{host}:{port}:{ip}"),
        ];
        Ok((url.to_string(), args))
    }
}

impl Net for Curl {
    fn fetch(&self, url: &str) -> Result<Value> {
        let (url, mut args) = self.target(url)?;
        args.extend([
            "--header".into(),
            format!(
                "Accept: {}, {}",
                Vocabulary::ActivityJson.text(),
                Vocabulary::LdJson.text()
            ),
            "--header".into(),
            "User-Agent: LosOS".into(),
            "--".into(),
            url.clone(),
        ]);
        let out = Command::new("curl")
            .args(&args)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| Error::Store(format!("curl: {e}")))?;
        if !out.status.success() {
            return Err(Error::Invalid(format!(
                "{url} did not answer: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        if out.stdout.len() > Document::Largest.bytes() {
            return Err(Error::Invalid(format!("{url} sent too much")));
        }
        serde_json::from_slice(&out.stdout)
            .map_err(|_| Error::Invalid(format!("{url} sent no JSON")))
    }

    fn post(&self, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<()> {
        let (url, mut args) = self.target(url)?;
        for (k, v) in headers {
            if k.eq_ignore_ascii_case("host") {
                continue;
            }
            let v: String = v.chars().filter(|c| !c.is_control()).collect();
            args.extend(["--header".into(), format!("{k}: {v}")]);
        }
        args.extend([
            "--header".into(),
            format!("Content-Type: {}", Vocabulary::ActivityJson.text()),
            "--header".into(),
            "User-Agent: LosOS".into(),
            "--output".into(),
            "/dev/null".into(),
            "--data-binary".into(),
            "@-".into(),
            "--".into(),
            url.clone(),
        ]);
        let mut child = Command::new("curl")
            .args(&args)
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
        if out.status.success() {
            Ok(())
        } else {
            Err(Error::Invalid(format!(
                "{url}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )))
        }
    }
}

/// Which addresses the box may reach for another server.
pub struct Addresses;

impl Addresses {
    /// Whether an address is one the box may call on a stranger's word: not
    /// loopback, the LAN, link-local, CGNAT, multicast or unspecified.
    #[must_use]
    pub fn public_ip(ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(v4) => {
                let o = v4.octets();
                !(v4.is_loopback()
                    || v4.is_private()
                    || v4.is_link_local()
                    || v4.is_broadcast()
                    || v4.is_multicast()
                    || v4.is_unspecified()
                    || v4.is_documentation()
                    || o[0] == 0
                    || (o[0] == 100 && (64..128).contains(&o[1]))
                    || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
                    || o[0] >= 240)
            }
            IpAddr::V6(v6) => {
                if let Some(v4) = v6.to_ipv4_mapped() {
                    return Addresses::public_ip(IpAddr::V4(v4));
                }
                let s = v6.segments();
                !(v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_multicast()
                    || (s[0] & 0xfe00) == 0xfc00
                    || (s[0] & 0xffc0) == 0xfe80)
            }
        }
    }
}
