use super::{Document, Vocabulary};
use crate::error::{Error, Result};
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::net::IpAddr;
use losos_public_address::Internet;
use serde_json::Value;
use url::Url;

/// One call to another server, as curl's arguments. Only https to a public
/// address, pinned with `--resolve` so that the name cannot turn into
/// another address between the check and the call. `allow_private` is for
/// the VM tests' own private network.
pub struct Call {
    url: String,
    host: String,
    port: u16,
    allow_private: bool,
}

impl Call {
    /// # Errors
    /// When `url` is not an address the box calls.
    pub fn to(url: &str, allow_private: bool) -> Result<Call> {
        let parsed = Url::parse(url).map_err(|_| Error::Invalid("not an address".into()))?;
        if parsed.scheme() != "https" && !(allow_private && parsed.scheme() == "http") {
            return Err(Error::Invalid("only https addresses".into()));
        }
        let host = parsed
            .host_str()
            .ok_or_else(|| Error::Invalid("no host".into()))?
            .to_string();
        Ok(Call {
            url: url.to_string(),
            host,
            port: parsed.port_or_known_default().unwrap_or(443),
            allow_private,
        })
    }

    /// The name and port to resolve.
    #[must_use]
    pub fn server(&self) -> (&str, u16) {
        (self.host.trim_matches(['[', ']']), self.port)
    }

    /// What to say when the name leads nowhere.
    #[must_use]
    pub fn unresolved(&self) -> Error {
        Error::Invalid(format!("{} does not resolve", self.host))
    }

    /// The first of the name's addresses the box may call.
    /// # Errors
    /// When there is none.
    pub fn pick(&self, addresses: impl Iterator<Item = IpAddr>) -> Result<IpAddr> {
        let mut addresses = addresses;
        addresses
            .find(|ip| self.allow_private || Internet::contains(*ip))
            .ok_or_else(|| Error::Invalid(format!("{} is not a public address", self.host)))
    }

    fn pinned(&self, ip: IpAddr, seconds: u64) -> Vec<String> {
        let ip = match ip {
            IpAddr::V6(v6) => format!("[{v6}]"),
            IpAddr::V4(v4) => v4.to_string(),
        };
        vec![
            "--silent".into(),
            "--show-error".into(),
            "--fail".into(),
            "--max-time".into(),
            seconds.max(1).to_string(),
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
            format!("{}:{}:{ip}", self.host, self.port),
        ]
    }

    /// curl's arguments to get the document from `ip`.
    #[must_use]
    pub fn fetch(&self, ip: IpAddr, seconds: u64) -> Vec<String> {
        let mut args = self.pinned(ip, seconds);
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
            self.url.clone(),
        ]);
        args
    }

    /// curl's arguments to post what it reads on its input to `ip`. curl
    /// writes `Host` itself.
    #[must_use]
    pub fn post(&self, ip: IpAddr, seconds: u64, headers: &[(String, String)]) -> Vec<String> {
        let mut args = self.pinned(ip, seconds);
        for (name, value) in headers {
            if name.eq_ignore_ascii_case("host") {
                continue;
            }
            let value: String = value
                .chars()
                .filter(|letter| !letter.is_control())
                .collect();
            args.extend(["--header".into(), format!("{name}: {value}")]);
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
            self.url.clone(),
        ]);
        args
    }

    /// The document curl printed.
    /// # Errors
    /// When curl failed and said why in `stderr`, or the answer is too large
    /// or no JSON.
    pub fn document(&self, fetched: bool, stdout: &[u8], stderr: &[u8]) -> Result<Value> {
        let url = &self.url;
        if !fetched {
            return Err(Error::Invalid(format!(
                "{url} did not answer: {}",
                String::from_utf8_lossy(stderr).trim()
            )));
        }
        if stdout.len() > Document::Largest.bytes() {
            return Err(Error::Invalid(format!("{url} sent too much")));
        }
        serde_json::from_slice(stdout).map_err(|_| Error::Invalid(format!("{url} sent no JSON")))
    }

    /// Whether the other server took a post.
    /// # Errors
    /// When curl failed and said why in `stderr`.
    pub fn taken(&self, posted: bool, stderr: &[u8]) -> Result<()> {
        if posted {
            Ok(())
        } else {
            Err(Error::Invalid(format!(
                "{}: {}",
                self.url,
                String::from_utf8_lossy(stderr).trim()
            )))
        }
    }
}

#[cfg(test)]
mod tests;
