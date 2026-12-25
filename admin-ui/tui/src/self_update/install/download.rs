//! Reading the release, its checksum, and its binary over the network.

use std::io::Read;

use super::agent::Agent;
use super::Install;
use crate::problem::Problem;
use crate::self_update::key::ReleaseKey;
use crate::self_update::release::{Machine, MatchedAssets, Release};

/// Reading the release, its checksum, and its binary over the network.
pub(crate) struct Download;

impl Download {
    pub(crate) fn fetch_release(
        agent: &ureq::Agent,
        url: &str,
        tag: Option<&str>,
    ) -> Result<Release, Problem> {
        let response = agent
            .get(url)
            .set("User-Agent", &Agent::user_agent())
            .set("Accept", "application/vnd.github+json")
            .call();
        let text = match response {
            Ok(response) => response.into_string().map_err(|error| {
                Problem::new(
                    "losos::self_update::release",
                    format!("could not read the release information: {error}"),
                )
            })?,
            Err(ureq::Error::Status(404, _)) if tag.is_none() => {
                return Err(Problem::new(
                    "losos::self_update::release",
                    "no stable losos release was found on GitHub",
                )
                .help("Pass --tag <tag> to install a particular release."));
            }
            Err(ureq::Error::Status(status, _)) => {
                return Err(Problem::new(
                    "losos::self_update::release",
                    format!("GitHub answered {status} while looking for the release"),
                ));
            }
            Err(ureq::Error::Transport(error)) => {
                return Err(Problem::new(
                    "losos::self_update::release",
                    format!("could not reach GitHub: {error}"),
                ));
            }
        };
        serde_json::from_str(&text).map_err(|error| {
            Problem::new(
                "losos::self_update::release",
                format!("could not read the release information: {error}"),
            )
        })
    }

    /// The release's `losos` for `machine`, checked against its published
    /// SHA-256 and, when there is a release key, that against its signature.
    pub(crate) fn program(
        agent: &ureq::Agent,
        release: &Release,
        machine: &Machine,
    ) -> Result<Vec<u8>, Problem> {
        let assets = release.match_assets(machine.os(), machine.arch())?;
        let checksum = Download::download_text(agent, assets.sha256_url())?;
        if let Some(key) = machine.key() {
            Download::signed(agent, &assets, &checksum, key)?;
        }
        let expected = Release::parse_sha256(&checksum)?;
        let bytes = Download::download_bytes(agent, assets.binary_url())?;
        Install::verify_sha256(&bytes, &expected)?;
        Ok(bytes)
    }

    /// The signature is over the checksum file, and that names the binary
    /// with its tag, so an old signed release cannot pass for a new one.
    fn signed(
        agent: &ureq::Agent,
        assets: &MatchedAssets,
        checksum: &str,
        key: &ReleaseKey,
    ) -> Result<(), Problem> {
        let url = assets
            .signature_url()
            .as_deref()
            .ok_or_else(|| ReleaseKey::problem("the release carries no signature"))?;
        key.verify(checksum.as_bytes(), &Download::download_bytes(agent, url)?)?;
        if checksum.split_whitespace().nth(1) == Some(assets.binary_name().as_str()) {
            return Ok(());
        }
        Err(ReleaseKey::problem(
            "the release's signature is for another file",
        ))
    }

    fn download_text(agent: &ureq::Agent, url: &str) -> Result<String, Problem> {
        agent
            .get(url)
            .set("User-Agent", &Agent::user_agent())
            .call()
            .map_err(|error| Download::download_problem(url, &error))?
            .into_string()
            .map_err(|error| {
                Problem::new(
                    "losos::self_update::download",
                    format!("could not read {url}: {error}"),
                )
            })
    }

    fn download_bytes(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>, Problem> {
        let response = agent
            .get(url)
            .set("User-Agent", &Agent::user_agent())
            .call()
            .map_err(|error| Download::download_problem(url, &error))?;
        let mut bytes = Vec::new();
        response
            .into_reader()
            .read_to_end(&mut bytes)
            .map_err(|error| {
                Problem::new(
                    "losos::self_update::download",
                    format!("could not read {url}: {error}"),
                )
            })?;
        Ok(bytes)
    }

    fn download_problem(url: &str, error: &ureq::Error) -> Problem {
        Problem::new(
            "losos::self_update::download",
            format!("could not download {url}: {error}"),
        )
    }
}
