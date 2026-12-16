//! lososd's plugins: WebAssembly components that do the daemon's work.
//!
//! The host itself is `losos-plugin-host` from losos-project/common, shared
//! with LosOS Desktop: loading, trust, manifests, the checked imports and
//! the limits. Each area of the admin API (the look, people, storage, apps,
//! the market, …) is a plugin: a component written against common's `wit/`
//! (with its SDK, `losos-plugin`) and a manifest that lists its routes and
//! everything its imports may touch. What is lososd's own lives here and in
//! `crate::http`: where the plugins load from, and the section checks and
//! routes a plugin's `dispatch.call` reaches (`crate::http`'s host).
//!
//! * **Where from.** Only a read-only directory in the Nix store;
//!   `LOSOS_PLUGIN_DIR` names it and the NixOS module sets it to
//!   `losos.backend.plugins`. Anything writable, anything outside the
//!   store, and lososd refuses to start.
//! * **What with.** No WASI: a plugin has no files, clock or sockets of its
//!   own. Every import checks the manifest first.

pub use losos_plugin_host::wit;
pub use losos_plugin_host::{Host, Loaded, Matched, Runtime, Trust};

mod host_side;
pub(crate) use host_side::PluginHost;

use anyhow::Context;
use std::path::Path;

/// The name lososd goes by: plugins read it as `host-name`, and a failed
/// call sends a person to the lososd journal.
pub const HOST_NAME: &str = "lososd";

/// The plugins `LOSOS_PLUGIN_DIR` names, under [`trust_from_env`]. No
/// directory at all is a daemon with only its own routes, which is what the
/// binary's tests start; the NixOS module always sets one.
pub fn from_env() -> anyhow::Result<Runtime> {
    let env = |var: &str| std::env::var(var).ok();
    match std::env::var_os("LOSOS_PLUGIN_DIR").filter(|d| !d.is_empty()) {
        Some(dir) => Runtime::load(Path::new(&dir), &trust_from_env(), &env, HOST_NAME)
            .with_context(|| format!("loading the plugins in {}", dir.to_string_lossy())),
        None => {
            tracing::warn!("LOSOS_PLUGIN_DIR is not set; no plugin routes are served");
            Ok(Runtime::empty(HOST_NAME)?)
        }
    }
}

/// The Nix store, read-only and root's, always, in a release build. A debug
/// build, which is what `cargo test` runs as the daemon, also takes
/// `LOSOS_PLUGIN_TRUST_ROOT`: a directory whose sealed files stand in for
/// the store, without the mount and owner checks a test cannot meet. No
/// package ever ships a debug build (nix/packages.nix builds release).
#[must_use]
pub fn trust_from_env() -> Trust {
    #[cfg(debug_assertions)]
    if let Some(root) = std::env::var_os("LOSOS_PLUGIN_TRUST_ROOT").filter(|r| !r.is_empty()) {
        tracing::warn!("debug build: plugins load from LOSOS_PLUGIN_TRUST_ROOT, unchecked mount");
        return Trust::unchecked_mount(root);
    }
    Trust::sealed("/nix/store")
}

#[cfg(test)]
mod tests {
    use losos_plugin_host::Manifest;

    #[test]
    fn statistics_loads_on_a_box_without_traefik() {
        // Traefik's URL is set only where apps.nix runs; a box without it
        // must still start lososd, and the plugin then says there is
        // nothing to count.
        let json = include_bytes!("../../plugins/statistics/manifest.json");
        let none = |_: &str| None;
        let m = Manifest::parse(json, "statistics", &none).unwrap();
        assert!(m.http.is_empty());
        assert_eq!(m.config["traefik"], "");
        let set = |v: &str| (v == "LOSOS_TRAEFIK_URL").then(|| "http://127.0.0.1:8089".to_string());
        let m = Manifest::parse(json, "statistics", &set).unwrap();
        assert_eq!(m.http, ["http://127.0.0.1:8089"]);
        assert_eq!(m.config["traefik"], "http://127.0.0.1:8089");
    }
}
