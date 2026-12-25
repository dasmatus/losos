//! Every integration test of the terminal client in one binary, so the
//! shared box and edge doubles in `common` compile once.

mod add_disk;
mod agents;
mod app;
mod auth;
mod bfs;
mod commands;
mod common;
mod companion_call;
mod companion_wire;
mod computer;
mod credentials;
mod envelope;
mod graph;
mod install;
mod keychain;
mod login;
mod lsp;
mod pane_questions;
mod panes;
mod real_tools;
mod terminal;
mod tls;
