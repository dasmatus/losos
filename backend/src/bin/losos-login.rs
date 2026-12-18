//! `losos-login`: LosOS Login's sign-in service, on a Unix socket nginx
//! reaches, apart from lososd ([`losos_ctl::signon`]).

#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::pedantic, clippy::perf, clippy::too_many_lines)]

use actix_web::{web, App, HttpServer};
use clap::Parser;
use losos_ctl::people::People;
use losos_ctl::signon::factor::seal::SealKey;
use losos_ctl::signon::http::{Asked, Route};
use losos_ctl::signon::page::{Assets, SignInPage};
use losos_ctl::signon::service::Service;
use losos_ctl::signon::store::Store;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Sign people in to the box for nginx")]
struct Cli {
    /// The Unix socket nginx asks.
    #[arg(long, required_unless_present = "listen", conflicts_with = "listen")]
    socket: Option<PathBuf>,
    /// A loopback address to listen on instead, as Authelia did.
    #[arg(long)]
    listen: Option<std::net::SocketAddr>,
    /// The people file lososd writes.
    #[arg(long)]
    people: PathBuf,
    /// The session file, made if missing; second factors are kept in it.
    #[arg(long)]
    sessions: PathBuf,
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
    let mut service = Service::new(People::new(cli.people, None), Store::open(&cli.sessions)?);
    if let Some(path) = &cli.factor_key {
        service = service.with_seal(SealKey::load(path)?);
    }
    let service = web::Data::new(service);
    Sweep::Every.start(service.clone());
    let assets = Assets {
        tokens: cli.tokens,
        logo: cli.logo,
    };
    actix_web::rt::System::new().block_on(async move {
        let server = HttpServer::new(move || {
            App::new()
                .configure(|cfg| Route::register(cfg, service.clone()))
                .configure(|cfg| SignInPage::register(cfg, assets.clone()))
        })
        .workers(2);
        let server = match (cli.listen, cli.socket) {
            (Some(address), _) => {
                tracing::info!(%address, "sign-in up");
                server.bind(address)?
            }
            (None, Some(socket)) => {
                let _ = std::fs::remove_file(&socket);
                let server = server.bind_uds(&socket)?;
                // Owner and group (nginx's) only.
                std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o660))?;
                tracing::info!(socket = %socket.display(), "sign-in up");
                server
            }
            (None, None) => anyhow::bail!("give --socket or --listen"),
        };
        server.run().await.map_err(anyhow::Error::from)
    })?;
    Ok(())
}
