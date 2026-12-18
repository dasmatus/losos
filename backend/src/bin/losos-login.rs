//! `losos-login`: LosOS Login's sign-in service, on a Unix socket nginx
//! reaches, apart from lososd ([`losos_ctl::signon`]).

#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::pedantic, clippy::perf, clippy::too_many_lines)]

use actix_web::{web, App, HttpServer};
use clap::{Parser, Subcommand};
use losos_ctl::people::People;
use losos_ctl::signon::factor::seal::SealKey;
use losos_ctl::signon::http::{Asked, Route};
use losos_ctl::signon::import::files::ImportFiles;
use losos_ctl::signon::page::{Assets, SignInPage};
use losos_ctl::signon::service::Service;
use losos_ctl::signon::store::Store;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Sign people in to the box for nginx")]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    /// The Unix socket nginx asks.
    #[arg(long, required = true)]
    socket: Option<PathBuf>,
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
        #[arg(long)]
        sessions: PathBuf,
        /// LosOS Login's key for authenticator app secrets (made if missing).
        #[arg(long)]
        factor_key: PathBuf,
        /// Where the JSON report of what was carried goes.
        #[arg(long)]
        report: PathBuf,
    },
}

/// How often expired sessions are swept, in seconds.
#[derive(Clone, Copy)]
enum Sweep {
    Every,
}

impl Sweep {
    fn seconds(self) -> u64 {
        match self {
            Self::Every => 600,
        }
    }

    fn start(self, service: web::Data<Service>) {
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(self.seconds()));
            service.sweep(Asked::now());
        });
    }
}

fn main() -> anyhow::Result<()> {
    losos_trace::Stderr::init("info");
    let cli = Cli::parse();
    if let Some(Command::ImportAuthelia {
        authelia_db,
        authelia_key,
        sessions,
        factor_key,
        report,
    }) = cli.command
    {
        let files = ImportFiles {
            authelia_db,
            authelia_key,
            sessions,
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
        return Ok(());
    }
    let (Some(socket), Some(people), Some(sessions)) = (cli.socket, cli.people, cli.sessions)
    else {
        anyhow::bail!("--socket, --people and --sessions are needed");
    };
    let mut service = Service::new(People::new(people, None), Store::open(&sessions)?);
    if let Some(path) = &cli.factor_key {
        service = service.with_seal(SealKey::load(path)?);
    }
    let service = web::Data::new(service);
    Sweep::Every.start(service.clone());
    let assets = Assets {
        tokens: cli.tokens,
        logo: cli.logo,
    };
    let _ = std::fs::remove_file(&socket);
    actix_web::rt::System::new().block_on(async move {
        let server = HttpServer::new(move || {
            App::new()
                .configure(|cfg| Route::register(cfg, service.clone()))
                .configure(|cfg| SignInPage::register(cfg, assets.clone()))
        })
        .workers(2)
        .bind_uds(&socket)?;
        // Owner and group (nginx's) only.
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o660))?;
        tracing::info!(socket = %socket.display(), "sign-in up");
        server.run().await
    })?;
    Ok(())
}
