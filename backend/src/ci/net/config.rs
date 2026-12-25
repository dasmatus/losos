//! Where a service of the box finds the edge, and which token it shows.

use super::EdgeConfig;
use losos_ci_core::edge::EdgeUrl;
use std::path::PathBuf;

impl EdgeConfig {
    pub(super) fn token(&self) -> Option<String> {
        let path = self.token_file.as_ref()?;
        let token = std::fs::read_to_string(path).ok()?;
        let token = token.trim();
        (!token.is_empty()).then(|| token.to_string())
    }

    /// From `LOSOS_CI_*`, set by modules/ci.nix. The token is a systemd
    /// credential, so only this service reads it.
    #[must_use]
    pub fn from_env() -> Option<EdgeConfig> {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        let token_file = std::env::var_os("CREDENTIALS_DIRECTORY")
            .map(|dir| PathBuf::from(dir).join("edge-token"))
            .filter(|p| p.exists())
            .or_else(|| var("LOSOS_CI_TOKEN_FILE").map(PathBuf::from));
        Some(EdgeConfig {
            path_file: var("LOSOS_EDGE_PATH_FILE")
                .unwrap_or_else(|| "/run/losos/edge-path.env".into())
                .into(),
            none_file: var("LOSOS_EDGE_NONE_FILE")
                .unwrap_or_else(|| "/run/losos/edge-none".into())
                .into(),
            registrar_url: var("LOSOS_CI_REGISTRAR_URL").unwrap_or_default(),
            appliance_id: var("LOSOS_CI_APPLIANCE_ID")?,
            token_file,
            curl: "curl".into(),
        })
    }

    /// lososd's own way to the edge: the token is the file the box keeps it
    /// in, since lososd holds no credential of Mesh CI's.
    pub(crate) fn of_lososd() -> Self {
        let var = |name: &str| std::env::var(name).unwrap_or_default();
        Self {
            path_file: var("LOSOS_EDGE_PATH_FILE").into(),
            none_file: var("LOSOS_EDGE_NONE_FILE").into(),
            registrar_url: var("LOSOS_REGISTRAR_URL"),
            appliance_id: var("LOSOS_APPLIANCE_ID"),
            token_file: Some(var("LOSOS_PROXY_TOKEN_FILE").into()),
            curl: "curl".into(),
        }
    }

    /// The registrar to call now, or `None` with no edge in reach.
    pub(crate) fn url(&self) -> Option<String> {
        if self.none_file.exists() || self.token().is_none() {
            return None;
        }
        let path_file = std::fs::read_to_string(&self.path_file).ok();
        EdgeUrl::choose(path_file.as_deref(), &self.registrar_url)
    }
}
