//! `losos`, the terminal client for `LosOS` boxes and edges: the web UI's
//! panes in a terminal, and a few commands for scripts. A box signs in
//! through `LosOS` Login (docs/terminal-access.md); an edge still uses the
//! signed envelope.

/// The crate's version, or what the build names it (`LOSOS_VERSION`).
/// Kept at the root so the CLI/API surface can name it without the TTY UI
/// tree (which is gated out on wasm32).
pub const VERSION: &str = match option_env!("LOSOS_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

pub mod agents;
/// The API the LosOS app (admin-ui/app/src-tauri) drives.
#[cfg(not(target_arch = "wasm32"))]
pub mod app;
pub mod bfs;
pub mod box_session;
pub mod cli;
pub mod commands;
pub mod computer;
/// Boxes on the LAN by mDNS (`_losos._tcp`), for the app's Connect screen.
#[cfg(not(target_arch = "wasm32"))]
pub mod discover;
pub mod envelope;
/// Questions to a box's GraphQL API.
pub mod graph;
pub mod http;
pub mod i18n;
pub mod keychain;
/// `.local` names over mDNS, which the static build's resolver cannot ask.
#[cfg(not(target_arch = "wasm32"))]
pub mod local_name;
pub mod logging;
#[cfg(not(target_arch = "wasm32"))]
mod num;
pub mod oidc;
#[cfg(not(target_arch = "wasm32"))]
pub mod options_cli;
pub mod problem;
pub mod prompt;
pub mod self_update;
/// `losos sync`, also run in the app on phones, which have no `losos`.
pub mod sync;
pub mod theme;
#[cfg(not(target_arch = "wasm32"))]
pub mod tui;
pub mod vault;
