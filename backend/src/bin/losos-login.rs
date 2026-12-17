//! `losos-login`: LosOS Login's sign-in service, on a Unix socket nginx
//! reaches, apart from lososd ([`losos_ctl::signon`]).

#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::pedantic, clippy::perf, clippy::too_many_lines)]

use actix_web::{web, App, HttpServer};
use clap::Parser;
use losos_ctl::people::People;
use losos_ctl::signon::http::{Asked, Route};
use losos_ctl::signon::oauth::clients::Clients;
use losos_ctl::signon::oauth::http::OauthRoute;
use losos_ctl::signon::oauth::store::Grants;
use losos_ctl::signon::oauth::Oauth;
use losos_ctl::signon::page::{Assets, SignInPage};
use losos_ctl::signon::service::Service;
use losos_ctl::signon::store::Store;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Sign people in to the box for nginx")]
struct Cli {
    /// The Unix socket nginx asks.
    #[arg(long)]
    socket: PathBuf,
    /// The people file lososd writes.
    #[arg(long)]
    people: PathBuf,
    /// The session file, made if missing.
    #[arg(long)]
    sessions: PathBuf,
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

    fn start(self, service: web::Data<Service>, oauth: Option<web::Data<Oauth>>) {
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(self.seconds()));
            service.sweep(Asked::now());
            if let Some(oauth) = &oauth {
                oauth.sweep(Asked::now());
            }
        });
    }
}

fn main() -> anyhow::Result<()> {
    losos_trace::Stderr::init("info");
    let cli = Cli::parse();
    let oauth = match (&cli.oauth_clients, &cli.grants) {
        (Some(clients), Some(grants)) => Some(web::Data::new(Oauth::new(
            Clients::load(clients)?,
            Grants::open(grants)?,
            People::new(cli.people.clone(), None),
        ))),
        _ => None,
    };
    let service = web::Data::new(Service::new(
        People::new(cli.people, None),
        Store::open(&cli.sessions)?,
    ));
    Sweep::Every.start(service.clone(), oauth.clone());
    let assets = Assets {
        tokens: cli.tokens,
        logo: cli.logo,
    };
    let _ = std::fs::remove_file(&cli.socket);
    actix_web::rt::System::new().block_on(async move {
        let server = HttpServer::new(move || {
            App::new()
                .configure(|cfg| Route::register(cfg, service.clone()))
                .configure(|cfg| SignInPage::register(cfg, assets.clone()))
                .configure(|cfg| {
                    if let Some(oauth) = &oauth {
                        OauthRoute::register(cfg, oauth.clone());
                    }
                })
        })
        .workers(2)
        .bind_uds(&cli.socket)?;
        // Owner and group (nginx's) only.
        std::fs::set_permissions(&cli.socket, std::fs::Permissions::from_mode(0o660))?;
        tracing::info!(socket = %cli.socket.display(), "sign-in up");
        server.run().await
    })?;
    Ok(())
}
