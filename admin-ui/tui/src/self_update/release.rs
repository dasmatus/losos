//! What GitHub says about a published `losos` release: its tag, its assets,
//! and which of those assets belong to this machine.

use serde::Deserialize;

use super::key::ReleaseKey;
use crate::problem::Problem;

/// The parts of a GitHub release this client reads.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(tag_name), new)]
pub struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

/// One downloadable file of a release.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(new)]
pub struct Asset {
    name: String,
    browser_download_url: String,
}

/// The binary and checksum assets a release has for this machine.
#[derive(Debug, losos_fields::Fields)]
#[fields(get)]
pub struct MatchedAssets {
    binary_name: String,
    binary_url: String,
    sha256_url: String,
    /// The signature over the checksum file, which names the binary.
    signature_url: Option<String>,
}

/// The computer a release is fetched for, and the key it must be signed with.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, build)]
pub struct Machine {
    os: String,
    arch: String,
    key: Option<ReleaseKey>,
}

impl Machine {
    /// This computer, with the key this build carries.
    ///
    /// # Errors
    /// When that key cannot be read.
    pub fn this() -> Result<Machine, Problem> {
        Ok(Machine {
            os: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            key: ReleaseKey::built_in()?,
        })
    }
}

impl Release {
    /// The repository's GitHub API base, without a trailing slash.
    #[must_use]
    pub fn api_base() -> &'static str {
        "https://api.github.com/repos/dasmatus/losos"
    }

    /// The release to ask for: the latest stable one, or `tag` when given.
    #[must_use]
    pub fn url(api_base: &str, tag: Option<&str>) -> String {
        let base = api_base.trim_end_matches('/');
        match tag {
            None => format!("{base}/releases/latest"),
            Some(tag) => format!("{base}/releases/tags/{tag}"),
        }
    }

    /// A version without surrounding space or its single leading `v`.
    #[must_use]
    pub fn normalize(version: &str) -> &str {
        let version = version.trim();
        version
            .strip_prefix('v')
            .or_else(|| version.strip_prefix('V'))
            .unwrap_or(version)
    }

    /// Whether two version spellings name the same release.
    #[must_use]
    pub fn same_version(current: &str, target: &str) -> bool {
        Release::normalize(current) == Release::normalize(target)
    }

    /// The asset `cli-release.yml` publishes for this machine and tag.
    #[must_use]
    pub fn asset_name(os: &str, arch: &str, tag: &str) -> String {
        format!("losos-{os}-{arch}-{tag}")
    }

    /// Pick the binary and its `.sha256` sidecar out of this release.
    ///
    /// # Errors
    /// When either asset is missing.
    pub fn match_assets(&self, os: &str, arch: &str) -> Result<MatchedAssets, Problem> {
        let name = Release::asset_name(os, arch, &self.tag_name);
        let Some(binary) = self.assets.iter().find(|asset| asset.name == name) else {
            return Err(Problem::new(
                "losos::self_update::asset",
                format!("release {} has no asset named {name}", self.tag_name),
            ));
        };
        let checksum_name = format!("{name}.sha256");
        let Some(checksum) = self.assets.iter().find(|asset| asset.name == checksum_name) else {
            return Err(Problem::new(
                "losos::self_update::asset",
                format!(
                    "release {} has no checksum asset named {checksum_name}",
                    self.tag_name
                ),
            ));
        };
        let signature_name = format!("{checksum_name}.sig");
        let signature = self.assets.iter().find(|one| one.name == signature_name);
        Ok(MatchedAssets {
            binary_name: binary.name.clone(),
            binary_url: binary.browser_download_url.clone(),
            sha256_url: checksum.browser_download_url.clone(),
            signature_url: signature.map(|one| one.browser_download_url.clone()),
        })
    }

    /// The digest in a `sha256sum` file, lowercased.
    ///
    /// # Errors
    /// When the first field is not 64 hexadecimal characters.
    pub fn parse_sha256(content: &str) -> Result<String, Problem> {
        let digest = content.split_whitespace().next().unwrap_or_default();
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(Problem::new(
                "losos::self_update::sha256",
                "the checksum file does not contain a 64-character SHA-256 digest",
            ));
        }
        Ok(digest.to_ascii_lowercase())
    }
}
