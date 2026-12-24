//! Every integration test of the terminal client in one binary, so the
//! shared box and edge doubles in `common` compile once.

mod add_disk;
mod agents;
mod app;
mod auth;
mod bfs;
mod commands;
mod common;
mod computer;
mod envelope;
mod install;
mod keychain;
mod login;
mod panes;
mod real_tools;
mod terminal;
mod tls;
