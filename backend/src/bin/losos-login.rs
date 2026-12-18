//! `losos-login`: LosOS Login's sign-in service, apart from lososd
//! ([`losos_ctl::signon`]). It answers nginx on a Unix socket or a
//! loopback port ([`losos_ctl::signon::serve`]).

#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::pedantic, clippy::perf, clippy::too_many_lines)]

use clap::Parser;
use losos_ctl::signon::page::Assets;
use losos_ctl::signon::serve::{Listen, Serve};
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Sign people in to the box for nginx")]
struct Cli {
    /// The Unix socket nginx asks.
    #[arg(long, required_unless_present = "listen", conflicts_with = "listen")]
    socket: Option<PathBuf>,
    /// A loopback address to answer on instead of a socket.
    #[arg(long)]
    listen: Option<SocketAddr>,
    /// The people file lososd writes.
    #[arg(long, required = true)]
    people: Option<PathBuf>,
    /// The session file, made if missing; second factors are kept in it.
    #[arg(long, required = true)]
    sessions: Option<PathBuf>,
    /// The key authenticator app secrets are sealed with (made if missing).
    /// Without it, people can use passkeys but cannot add an app.
    #[arg(long)]
    factor_key: Option<PathBuf>,
    /// The box's palette (the admin pages' tokens.css), for the page.
    #[arg(long)]
    tokens: Option<PathBuf>,
    /// The salmon shown beside the name on the page.
    #[arg(long)]
    logo: Option<PathBuf>,
    /// The OAuth clients (JSON); with it, the device code endpoints answer.
    #[arg(long, requires = "grants")]
    oauth_clients: Option<PathBuf>,
    /// The OAuth tokens file, made if missing.
    #[arg(long, requires = "oauth_clients")]
    grants: Option<PathBuf>,
}

impl Cli {
    fn serve(self) -> anyhow::Result<Serve> {
        let listen = match (self.listen, self.socket) {
            (Some(address), _) => Listen::Port(address),
            (None, Some(socket)) => Listen::Socket(socket),
            (None, None) => anyhow::bail!("give --socket or --listen"),
        };
        let (Some(people), Some(sessions)) = (self.people, self.sessions) else {
            anyhow::bail!("--people and --sessions are needed");
        };
        Ok(Serve {
            listen,
            people,
            sessions,
            factor_key: self.factor_key,
            assets: Assets {
                tokens: self.tokens,
                logo: self.logo,
            },
            oauth: self.oauth_clients.zip(self.grants),
        })
    }
}

fn main() -> anyhow::Result<()> {
    losos_trace::Stderr::init("info");
    Cli::parse().serve()?.run()
}
