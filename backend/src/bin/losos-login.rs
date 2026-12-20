//! `losos-login`: LosOS Login's sign-in service, apart from lososd
//! ([`losos_ctl::signon`]). It answers nginx on a Unix socket or a
//! loopback port ([`losos_ctl::signon::serve`]).

#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::pedantic, clippy::perf, clippy::too_many_lines)]

use clap::{Parser, Subcommand};
use losos_ctl::signon::http::Asked;
use losos_ctl::signon::import::files::ImportFiles;
use losos_ctl::signon::page::Assets;
use losos_ctl::signon::serve::{Listen, Serve};
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Sign people in to the box for nginx")]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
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
    #[arg(long, required_unless_present = "rqlite")]
    sessions: Option<PathBuf>,
    /// An rqlite URL to keep sessions and second factors in instead.
    #[arg(long)]
    rqlite: Option<String>,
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
    /// The admin pages' pixel field as one script, drawn behind the page.
    #[arg(long)]
    field: Option<PathBuf>,
    /// The field's still frame, shown without JavaScript.
    #[arg(long)]
    field_still: Option<PathBuf>,
    /// The OAuth clients (JSON); with it, the device code endpoints answer.
    #[arg(long)]
    oauth_clients: Option<PathBuf>,
    /// The OAuth tokens file, made if missing.
    #[arg(long, requires = "oauth_clients")]
    grants: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Carry authenticator apps and passkeys over from Authelia, once.
    /// Authelia's database is only read; a second run changes nothing.
    ImportAuthelia {
        /// Authelia's SQLite database.
        #[arg(long)]
        authelia_db: PathBuf,
        /// The file holding Authelia's storage encryption key.
        #[arg(long)]
        authelia_key: PathBuf,
        /// LosOS Login's session file, where second factors are kept.
        #[arg(long, required_unless_present = "rqlite")]
        sessions: Option<PathBuf>,
        /// An rqlite URL to import into instead of `--sessions`.
        #[arg(long)]
        rqlite: Option<String>,
        /// LosOS Login's key for authenticator app secrets (made if missing).
        #[arg(long)]
        factor_key: PathBuf,
        /// Where the JSON report of what was carried goes.
        #[arg(long)]
        report: PathBuf,
    },
}

impl Command {
    fn run(self) -> anyhow::Result<()> {
        let Command::ImportAuthelia {
            authelia_db,
            authelia_key,
            sessions,
            rqlite,
            factor_key,
            report,
        } = self;
        let files = ImportFiles {
            authelia_db,
            authelia_key,
            sessions,
            rqlite,
            factor_key,
            report,
        };
        let done = files.run(Asked::now())?;
        tracing::info!(
            apps = done.apps.carried,
            passkeys = done.passkeys.carried,
            skipped = done.skipped.len(),
            "second factors carried over from Authelia"
        );
        Ok(())
    }
}

impl Cli {
    fn serve(self) -> anyhow::Result<Serve> {
        let listen = match (self.listen, self.socket) {
            (Some(address), _) => Listen::Port(address),
            (None, Some(socket)) => Listen::Socket(socket),
            (None, None) => anyhow::bail!("give --socket or --listen"),
        };
        let Some(people) = self.people else {
            anyhow::bail!("--people is needed");
        };
        if self.sessions.is_none() && self.rqlite.is_none() {
            anyhow::bail!("give --sessions or --rqlite");
        }
        if self.oauth_clients.is_some() && self.grants.is_none() && self.rqlite.is_none() {
            anyhow::bail!("--grants is needed with --oauth-clients unless --rqlite is given");
        }
        Ok(Serve {
            listen,
            people,
            sessions: self.sessions,
            rqlite: self.rqlite,
            factor_key: self.factor_key,
            assets: Assets {
                tokens: self.tokens,
                logo: self.logo,
                field: self.field,
                still: self.field_still,
            },
            oauth_clients: self.oauth_clients,
            grants: self.grants,
        })
    }
}

fn main() -> anyhow::Result<()> {
    losos_trace::Stderr::init("info");
    let mut cli = Cli::parse();
    if let Some(command) = cli.command.take() {
        return command.run();
    }
    cli.serve()?.run()
}
