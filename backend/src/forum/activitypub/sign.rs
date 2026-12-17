use super::*;

/// A `Signature` header's parts.
#[derive(Debug, PartialEq, Eq)]
pub struct SignatureHeader {
    pub key_id: String,
    pub headers: Vec<String>,
    pub signature: Vec<u8>,
}

/// HTTP signatures, dates and `WebFinger`, as Mastodon speaks them.
pub struct Signatures;

impl Signatures {
    /// Seconds since 1970 as an RFC 3339 time in UTC.
    #[must_use]
    pub fn rfc3339(secs: i64) -> String {
        chrono::DateTime::from_timestamp(secs, 0)
            .unwrap_or_default()
            .format("%Y-%m-%dT%H:%M:%SZ")
            .to_string()
    }

    /// An HTTP date, as `Date:` carries it.
    #[must_use]
    pub fn http_date(secs: i64) -> String {
        chrono::DateTime::from_timestamp(secs, 0)
            .unwrap_or_default()
            .format("%a, %d %b %Y %H:%M:%S GMT")
            .to_string()
    }

    #[must_use]
    pub fn digest(body: &[u8]) -> String {
        format!(
            "SHA-256={}",
            base64::engine::general_purpose::STANDARD.encode(Sha256::digest(body))
        )
    }

    /// The string a signature covers: one `name: value` line per header named,
    /// `(request-target)` as `post /path`.
    #[must_use]
    pub fn signing_string(
        method: &str,
        path: &str,
        headers: &[(&str, String)],
        names: &[&str],
    ) -> String {
        names
            .iter()
            .map(|name| {
                if *name == "(request-target)" {
                    format!("(request-target): {} {path}", method.to_ascii_lowercase())
                } else {
                    let value = headers
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case(name))
                        .map_or("", |(_, v)| v.as_str());
                    format!("{name}: {value}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The `Signature` header for a POST of `body` to `url`.
    pub(crate) fn sign_post(
        private_pem: &str,
        key_id: &str,
        url: &str,
        body: &[u8],
        at: i64,
    ) -> Result<Vec<(String, String)>> {
        let parsed = url::Url::parse(url).map_err(|e| Error::Invalid(e.to_string()))?;
        let host = parsed.host_str().unwrap_or_default().to_string();
        let host = match parsed.port() {
            Some(p) => format!("{host}:{p}"),
            None => host,
        };
        let mut path = parsed.path().to_string();
        if let Some(q) = parsed.query() {
            path.push('?');
            path.push_str(q);
        }
        let headers = vec![
            ("host", host),
            ("date", Signatures::http_date(at)),
            ("digest", Signatures::digest(body)),
        ];
        let names = ["(request-target)", "host", "date", "digest"];
        let text = Signatures::signing_string("post", &path, &headers, &names);
        let key =
            RsaPrivateKey::from_pkcs8_pem(private_pem).map_err(|e| Error::Store(e.to_string()))?;
        let signature = SigningKey::<Sha256>::new(key).sign(text.as_bytes());
        let signature = base64::engine::general_purpose::STANDARD.encode(signature.to_bytes());
        let mut out: Vec<(String, String)> = headers
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect();
        out.push((
            "signature".into(),
            format!(
                "keyId=\"{key_id}\",algorithm=\"rsa-sha256\",headers=\"{}\",signature=\"{signature}\"",
                names.join(" ")
            ),
        ));
        Ok(out)
    }

    #[must_use]
    pub fn parse_signature(header: &str) -> Option<SignatureHeader> {
        let mut key_id = None;
        let mut names = None;
        let mut signature = None;
        for part in header.split(',') {
            let (k, v) = part.trim().split_once('=')?;
            let v = v.trim().trim_matches('"');
            match k.trim() {
                "keyId" => key_id = Some(v.to_string()),
                "headers" => {
                    names = Some(v.split_whitespace().map(str::to_ascii_lowercase).collect());
                }
                "signature" => {
                    signature = base64::engine::general_purpose::STANDARD.decode(v).ok();
                }
                _ => {}
            }
        }
        Some(SignatureHeader {
            key_id: key_id?,
            headers: names.unwrap_or_else(|| vec!["date".into()]),
            signature: signature?,
        })
    }

    /// Whether `sig` over the request is good under `public_pem`. The headers
    /// it covers must include the target, the host, the date and the body's
    /// digest, the date must be within an hour, and the digest must be the
    /// body's.
    pub(crate) fn verify(
        sig: &SignatureHeader,
        public_pem: &str,
        path: &str,
        headers: &[(&str, String)],
        body: &[u8],
        now: i64,
    ) -> Result<()> {
        for needed in ["(request-target)", "host", "date", "digest"] {
            if !sig.headers.iter().any(|h| h == needed) {
                return Err(Error::Invalid(format!(
                    "the signature does not cover {needed}"
                )));
            }
        }
        let header = |name: &str| {
            headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str())
        };
        if header("digest") != Some(Signatures::digest(body).as_str()) {
            return Err(Error::Invalid("the digest is not the body's".into()));
        }
        let date = header("date")
            .and_then(|d| chrono::DateTime::parse_from_rfc2822(d).ok())
            .ok_or_else(|| Error::Invalid("no date".into()))?;
        if (date.timestamp() - now).abs() > 3600 {
            return Err(Error::Invalid("the date is too far from now".into()));
        }
        let names: Vec<&str> = sig.headers.iter().map(String::as_str).collect();
        let text = Signatures::signing_string("post", path, headers, &names);
        let key = RsaPublicKey::from_public_key_pem(public_pem)
            .or_else(|_| {
                <RsaPublicKey as rsa::pkcs1::DecodeRsaPublicKey>::from_pkcs1_pem(public_pem)
            })
            .map_err(|e| Error::Invalid(format!("not a key: {e}")))?;
        let signature = Signature::try_from(sig.signature.as_slice())
            .map_err(|_| Error::Invalid("not a signature".into()))?;
        VerifyingKey::<Sha256>::new(key)
            .verify(text.as_bytes(), &signature)
            .map_err(|_| Error::Invalid("the signature does not match".into()))
    }
}
