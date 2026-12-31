//! Fetching the registry and packages, each checked against the sum its
//! publisher gives for it.

use crate::{Registry, Zip};
use alloc::{format, string::String, vec::Vec};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use core::fmt::Write as _;
use losos_plugin::{http, Config};
use serde_json::Value;
use sha2::{Digest, Sha256, Sha512};

/// The most a download may be. The plugin's memory holds one at a time.
enum Most {
    Bytes = 60 << 20,
    Redirects = 4,
}

pub struct Download;

impl Download {
    /// The newest release of Mason's registry.
    ///
    /// # Errors
    ///
    /// Why it could not be had, in words for a person.
    pub fn registry() -> Result<Registry, String> {
        let origin = Config::get_or("registry", "https://github.com");
        let releases = format!("{origin}/mason-org/mason-registry/releases");
        let newest = http::Request::get(&format!("{releases}/latest"))
            .fetch(Most::Bytes as u64)
            .map_err(|why| format!("GitHub did not answer: {why}"))?;
        let release = newest
            .header("location")
            .and_then(|to| to.rsplit('/').next());
        let release = release.ok_or("GitHub named no release of Mason's registry")?;
        let sums = Self::fetch(&format!("{releases}/download/{release}/checksums.txt"))?;
        let archive = Self::fetch(&format!("{releases}/download/{release}/registry.json.zip"))?;
        if !Self::is_listed(&sums, "registry.json.zip", &archive) {
            return Err("Mason's registry arrived damaged".into());
        }
        let list = Zip::file(&archive, "registry.json");
        list.and_then(|list| Registry::read(release, &list))
            .ok_or_else(|| "Mason's registry could not be read".into())
    }

    /// The package `name` of npm at a version, as the `.tgz` npm serves.
    ///
    /// # Errors
    ///
    /// Why it could not be had, in words for a person.
    pub fn npm(name: &str, version: &str) -> Result<Vec<u8>, String> {
        let origin = Config::get_or("npm", "https://registry.npmjs.org");
        let about = Self::fetch(&format!("{origin}/{name}/{version}"))?;
        let about: Value = serde_json::from_slice(&about).unwrap_or_default();
        let dist = &about["dist"];
        let (Some(from), Some(sum)) = (dist["tarball"].as_str(), dist["integrity"].as_str()) else {
            return Err(format!("npm has no package {name} {version}"));
        };
        let package = Self::fetch(from)?;
        if Self::is_whole(sum, &package) {
            Ok(package)
        } else {
            Err(format!("The package {name} {version} arrived damaged"))
        }
    }

    /// The file at `url`. The host follows no redirect, and refuses each
    /// address the manifest does not name.
    fn fetch(url: &str) -> Result<Vec<u8>, String> {
        let mut url = String::from(url);
        for _ in 0..Most::Redirects as usize {
            let site = url.split('/').nth(2).unwrap_or_default();
            let answer = http::Request::get(&url)
                .timeout_ms(300_000)
                .fetch(Most::Bytes as u64)
                .map_err(|why| format!("{site} did not answer: {why}"))?;
            match (answer.status, answer.header("location")) {
                (200, _) => return Ok(answer.body),
                (301..=308, Some(to)) => url = to.into(),
                (status, _) => return Err(format!("{site} answered {status}")),
            }
        }
        Err("The download was sent from one address to the next".into())
    }

    /// Whether `file` has the SHA-256 that a `checksums.txt` gives it.
    #[must_use]
    pub fn is_listed(sums: &[u8], name: &str, file: &[u8]) -> bool {
        let sum = Sha256::digest(file)
            .iter()
            .fold(String::new(), |mut sum, byte| {
                let _never = write!(sum, "{byte:02x}");
                sum
            });
        let sums = core::str::from_utf8(sums).unwrap_or_default();
        let mut lines = sums
            .lines()
            .filter_map(|line| line.split_once(char::is_whitespace));
        lines.any(|(listed, file)| file.trim() == name && listed == sum)
    }

    /// Whether `file` has the SHA-512 npm gives as its `integrity`.
    #[must_use]
    pub fn is_whole(integrity: &str, file: &[u8]) -> bool {
        let sum = STANDARD.encode(Sha512::digest(file));
        let mut sums = integrity.split_ascii_whitespace();
        sums.any(|given| given.strip_prefix("sha512-") == Some(sum.as_str()))
    }
}

#[cfg(test)]
mod tests;
