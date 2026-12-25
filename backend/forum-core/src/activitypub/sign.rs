use crate::{
    error::{Error, Result},
    times::Times,
};
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use rsa::{
    pkcs1::DecodeRsaPublicKey,
    pkcs1v15::{Signature, SigningKey, VerifyingKey},
    pkcs8::{DecodePrivateKey, DecodePublicKey},
    rand_core::CryptoRng,
    sha2::{Digest, Sha256},
    signature::{RandomizedSigner, SignatureEncoding, Verifier},
    PrivateKey, PublicKey,
};

/// A `Signature` header's parts.
#[derive(Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(key_id))]
pub struct SignatureHeader {
    key_id: String,
    headers: Vec<String>,
    signature: Vec<u8>,
}

/// HTTP signatures, as Mastodon speaks them.
pub struct Signatures;

impl Signatures {
    #[must_use]
    pub fn digest(body: &[u8]) -> String {
        format!("SHA-256={}", STANDARD.encode(Sha256::digest(body)))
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
                        .find(|(key, _)| key.eq_ignore_ascii_case(name))
                        .map_or("", |(_, value)| value.as_str());
                    format!("{name}: {value}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The headers of a POST of `body` to `url`, its `Signature` last.
    /// # Errors
    /// When the address or the key cannot be read.
    pub fn sign_post<Random: CryptoRng + ?Sized>(
        private_pem: &str,
        key_id: &str,
        url: &str,
        body: &[u8],
        at: i64,
        random: &mut Random,
    ) -> Result<Vec<(String, String)>> {
        let parsed = url::Url::parse(url).map_err(|error| Error::Invalid(error.to_string()))?;
        let host = parsed.host_str().unwrap_or_default().to_string();
        let host = match parsed.port() {
            Some(port) => format!("{host}:{port}"),
            None => host,
        };
        let mut path = parsed.path().to_string();
        if let Some(query) = parsed.query() {
            path.push('?');
            path.push_str(query);
        }
        let headers = vec![
            ("host", host),
            ("date", Times::http_date(at)),
            ("digest", Signatures::digest(body)),
        ];
        let names = ["(request-target)", "host", "date", "digest"];
        let text = Signatures::signing_string("post", &path, &headers, &names);
        let key = PrivateKey::from_pkcs8_pem(private_pem)
            .map_err(|error| Error::Store(error.to_string()))?;
        let signature = SigningKey::<Sha256>::new(key).sign_with_rng(random, text.as_bytes());
        let signature = STANDARD.encode(signature.to_bytes());
        let mut out: Vec<(String, String)> = headers
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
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
            let (key, value) = part.trim().split_once('=')?;
            let value = value.trim().trim_matches('"');
            match key.trim() {
                "keyId" => key_id = Some(value.to_string()),
                "headers" => {
                    names = Some(
                        value
                            .split_whitespace()
                            .map(str::to_ascii_lowercase)
                            .collect(),
                    );
                }
                "signature" => {
                    signature = STANDARD.decode(value).ok();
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

    /// Whether `sig` over the request is good under `public_pem`. It must cover
    /// the target, the host, the date (within an hour) and the body's digest,
    /// and the digest must be the body's.
    /// # Errors
    /// When any of that does not hold; the error says which.
    pub fn verify(
        sig: &SignatureHeader,
        public_pem: &str,
        path: &str,
        headers: &[(&str, String)],
        body: &[u8],
        now: i64,
    ) -> Result<()> {
        for needed in ["(request-target)", "host", "date", "digest"] {
            if !sig.headers.iter().any(|covered| covered == needed) {
                return Err(Error::Invalid(format!(
                    "the signature does not cover {needed}"
                )));
            }
        }
        let header = |name: &str| {
            headers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        };
        if header("digest") != Some(Signatures::digest(body).as_str()) {
            return Err(Error::Invalid("the digest is not the body's".into()));
        }
        let date = header("date")
            .and_then(|date| chrono::DateTime::parse_from_rfc2822(date).ok())
            .ok_or_else(|| Error::Invalid("no date".into()))?;
        if (date.timestamp() - now).abs() > 3600 {
            return Err(Error::Invalid("the date is too far from now".into()));
        }
        let names: Vec<&str> = sig.headers.iter().map(String::as_str).collect();
        let text = Signatures::signing_string("post", path, headers, &names);
        let key = PublicKey::from_public_key_pem(public_pem)
            .or_else(|_| <PublicKey as DecodeRsaPublicKey>::from_pkcs1_pem(public_pem))
            .map_err(|error| Error::Invalid(format!("not a key: {error}")))?;
        let signature = Signature::try_from(sig.signature.as_slice())
            .map_err(|_| Error::Invalid("not a signature".into()))?;
        VerifyingKey::<Sha256>::new(key)
            .verify(text.as_bytes(), &signature)
            .map_err(|_| Error::Invalid("the signature does not match".into()))
    }
}
