//! Where the registry keeps things, and how it asks to be signed in to.

use alloc::{format, string::String};

use serde_json::Value;

/// The addresses of one repository on an OCI registry.
#[derive(Clone, Debug)]
pub struct Repository {
    base: String,
}

impl Repository {
    /// `repository` is `host/name`; a non-empty `registry_url` (a test
    /// registry) replaces the host, and may be plain `http://`.
    #[must_use]
    pub fn new(repository: &str, registry_url: &str) -> Repository {
        let address = repository
            .trim_end_matches('/')
            .trim_start_matches("https://");
        let (host, name) = address.split_once('/').unwrap_or((address, ""));
        let registry = registry_url.trim_end_matches('/');
        let base = if registry.is_empty() {
            format!("https://{host}/v2/{name}")
        } else {
            format!("{registry}/v2/{name}")
        };
        Repository { base }
    }

    #[must_use]
    pub fn manifest_url(&self, hash: &str) -> String {
        format!("{}/manifests/{hash}", self.base)
    }

    #[must_use]
    pub fn blob_url(&self, digest: &str) -> String {
        format!("{}/blobs/{digest}", self.base)
    }
}

/// The `WWW-Authenticate: Bearer` answer to an unsigned request.
pub struct Challenge;

impl Challenge {
    /// The address that hands out the token the challenge asks for.
    #[must_use]
    pub fn token_url(header: &str) -> Option<String> {
        let fields = header.strip_prefix("Bearer ")?;
        let realm = Self::field(fields, "realm")?;
        let service = Self::field(fields, "service").unwrap_or_default();
        let scope = Self::field(fields, "scope").unwrap_or_default();
        Some(format!("{realm}?service={service}&scope={scope}"))
    }

    /// The token in the address's answer.
    #[must_use]
    pub fn token(body: &[u8]) -> Option<String> {
        let answer: Value = serde_json::from_slice(body).ok()?;
        let token = answer.get("token").or_else(|| answer.get("access_token"))?;
        token.as_str().map(String::from)
    }

    fn field<'header>(fields: &'header str, name: &str) -> Option<&'header str> {
        fields
            .split("\",")
            .filter_map(|field| field.trim().split_once("=\""))
            .find(|(key, _value)| *key == name)
            .map(|(_key, value)| value.trim_end_matches('"'))
    }
}
