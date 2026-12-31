//! losos appliance control plane.
//!
//! Two binaries share this library:
//!
//!   * **`lososd`** — a root systemd daemon that owns
//!     `/var/lib/losos/state.json`, exports the `org.losos1` D-Bus service and
//!     serves a Bearer-authed loopback HTTP API for the admin UI.
//!   * **`losos-ctl`** — a facade CLI that relays each subcommand to `lososd`
//!     over D-Bus, plus the `install` subcommand, which runs standalone on the
//!     installer ISO where no daemon exists.
//!
//! The layering is the point:
//!
//! ```text
//!   bin/losos-ctl ─ facade ──D-Bus──┐
//!                                   ├─► losos::cmd_* ──► dyn Losos ──┬─ io_backend (real)
//!   bin/lososd ──── dbus / http ────┘                                └─ fake       (tests)
//! ```
//!
//! [`losos`] holds the state machine and knows nothing about transports or
//! paths; [`io_backend`] and [`fake`] are the two interpreters of its effect
//! trait. That split is what lets the command logic be tested without a
//! filesystem, a bus or a `nixos-rebuild`.
//!
//! `backend/schema.json` is the normative wire specification for every JSON
//! document, D-Bus method and HTTP route here.

pub mod access;
pub use losos_state_core::add_disk;
pub mod agents;
pub mod ai;
pub mod app_names;
pub mod app_repo;
pub mod apps;
pub mod autoprovision;
pub mod backup;
pub mod builder;
pub mod calls;
pub mod chat;
pub mod chat_gifs;
pub mod ci;
pub mod cloud;
pub mod cloud_share;
pub mod companion;
pub mod compose;
pub mod config_repo;
pub mod contacts;
pub mod credentials;
pub mod dbus;
pub mod devices;
pub mod directory;
pub mod docker;
pub mod edge;
mod edge_call;
pub mod erase;
pub mod facade;
pub mod fake;
pub mod forge;
pub mod forum;
mod gateway_log;
pub mod graph;
pub mod graph_http;
pub mod graph_text;
pub mod grow;
pub mod guard;
pub mod host_name;
pub mod http;
pub mod ical;
pub mod install_console;
pub mod install_edge;
pub mod install_models;
pub mod install_report;
pub mod install_screen;
pub mod install_watch;
pub mod installer;
pub mod installer_io;
pub mod io_backend;
pub mod jobs;
pub mod jsx;
pub mod login;
pub mod logs;
pub mod losos;
pub mod mail;
pub mod mail_pgp;
pub mod mail_setup;
pub mod market;
pub mod mesh_folder;
pub mod mesh_sign;
pub mod provision;
pub use losos_state_core::{box_id, model, options, overrides};
pub mod moderation;
pub mod office;
pub mod office_rooms;
#[cfg(test)]
mod older_tables;
pub mod password_rules;
pub use losos_agents_core::patience;
pub mod people;
pub mod pictures;
pub mod pins;
pub mod plugin;
pub mod profiles;
pub mod receipt;
pub mod recovery;
mod repair;
pub mod repos_rooms;
pub mod ring_crypto;
pub mod roles;
mod room_id;
pub mod schizo;
pub mod sections;
mod sent;
pub mod setup;
pub mod sheets;
pub mod signin;
pub mod signon;
pub mod site;
#[cfg(test)]
mod stand_in;
pub mod store;
pub mod super_duper_secure;
pub mod supervisor;
mod t3code_edge;
mod t3code_env;
pub mod tag;
pub mod textsearch;
pub mod user_apps;
pub mod vcard;
pub mod version;
mod vm_upload;
pub mod vouched;
pub mod windows;

pub use losos_installer_core::unlock as install_unlock;
pub use losos_market_core::escrow as escrow_key;
