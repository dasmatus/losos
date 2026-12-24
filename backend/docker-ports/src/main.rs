//! The ports containers publish, open on the box's firewall for as long as
//! they are published (`modules/docker/ports.nix`).
//!
//! `losos-docker-ports plugin` runs inside a Docker, as its managed plugin.
//! `losos-docker-ports gate ACCOUNT...` runs on the box, as root.

mod docker;
mod firewall;
mod gate;
mod lease;
mod plugin;
mod port;
mod published;
mod services;
mod sockets;

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    let done = match words.next().as_deref() {
        Some("plugin") => plugin::Plugin::in_docker().run(),
        Some("gate") => gate::Gate::on_the_box(words.collect()).run(),
        _ => Err(std::io::Error::other(
            "usage: losos-docker-ports plugin | gate ACCOUNT...",
        )),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("losos-docker-ports: {error}");
            ExitCode::FAILURE
        }
    }
}
