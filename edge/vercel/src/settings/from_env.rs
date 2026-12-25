//! The settings as the environment gives them.

use super::{
    store_from_env, Settings, TenantSpec, DEFAULT_PORT_RANGE, DEFAULT_STATE_DIR, DEFAULT_TTL,
    PORT_RANGE_VAR, STATE_DIR_VAR, TENANTS_VAR, TTL_VAR,
};
use miette::{miette, IntoDiagnostic as _, Result, WrapErr as _};
use std::collections::BTreeMap;
use std::path::PathBuf;

impl Settings {
    /// Read the environment.
    /// # Errors
    /// On a missing or malformed whitelist or store, so a half-configured
    /// project refuses to start rather than answering 401 to every box.
    pub fn from_env() -> Result<Self> {
        let raw = std::env::var(TENANTS_VAR)
            .map_err(|_| miette!("{TENANTS_VAR} is not set; see edge/vercel/README.md"))?;
        let tenants: BTreeMap<String, TenantSpec> = serde_json::from_str(&raw)
            .into_diagnostic()
            .wrap_err_with(|| format!("{TENANTS_VAR} is not a JSON object of tenants"))?;
        let store = store_from_env()?;
        Ok(Self {
            tenants,
            heartbeat_ttl: std::env::var(TTL_VAR).unwrap_or_else(|_| DEFAULT_TTL.to_string()),
            port_range: std::env::var(PORT_RANGE_VAR)
                .unwrap_or_else(|_| DEFAULT_PORT_RANGE.to_string()),
            state_dir: std::env::var(STATE_DIR_VAR)
                .map_or_else(|_| PathBuf::from(DEFAULT_STATE_DIR), PathBuf::from),
            store,
        })
    }
}
