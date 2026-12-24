//! Running `losos-login`: the files it is given, the routes it answers and
//! where it listens. The binary only reads its command line into
//! [`Serve`].

use super::factor::seal::SealKey;
use super::http::{Asked, Route};
use super::oauth::clients::ClientsFile;
use super::oauth::http::OauthRoute;
use super::oauth::store::Grants;
use super::oauth::Oauth;
use super::page::{Assets, SignInPage};
use super::service::Service;
use super::sql::RqliteAt;
use super::store::Store;
use crate::people::People;
use actix_web::{web, App, HttpServer};
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// Where the service answers: nginx's Unix socket, or a loopback port.
#[derive(Debug, Clone)]
pub enum Listen {
    Socket(PathBuf),
    Port(SocketAddr),
}

/// Everything the service is started with.
#[derive(Debug, Clone)]
pub struct Serve {
    pub listen: Listen,
    pub people: PathBuf,
    pub sessions: Option<PathBuf>,
    pub rqlite: Option<RqliteAt>,
    pub factor_key: Option<PathBuf>,
    pub assets: Assets,
    /// The OAuth clients file and, without rqlite, the grants file.
    pub oauth_clients: Option<PathBuf>,
    pub grants: Option<PathBuf>,
}

/// How often expired sessions and grants are swept, in seconds.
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

impl Serve {
    fn service(&self) -> anyhow::Result<web::Data<Service>> {
        let store = if let Some(access) = &self.rqlite {
            Store::rqlite(access)?
        } else {
            let sessions = self
                .sessions
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("--sessions is needed without --rqlite"))?;
            Store::open(sessions)?
        };
        let mut service = Service::new(People::new(self.people.clone(), None), store);
        if let Some(path) = &self.factor_key {
            service = service.with_seal(SealKey::load(path)?);
        }
        Ok(web::Data::new(service))
    }

    fn oauth(&self) -> anyhow::Result<Option<web::Data<Oauth>>> {
        let Some(clients) = &self.oauth_clients else {
            return Ok(None);
        };
        let grants = if let Some(access) = &self.rqlite {
            Grants::rqlite(access)?
        } else {
            let grants = self
                .grants
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("--grants is needed without --rqlite"))?;
            Grants::open(grants)?
        };
        Ok(Some(web::Data::new(Oauth::new(
            ClientsFile::load(clients)?,
            grants,
            People::new(self.people.clone(), None),
        ))))
    }

    /// Start the service and answer until it is stopped.
    ///
    /// # Errors
    /// When a file cannot be opened or the address cannot be bound.
    pub fn run(self) -> anyhow::Result<()> {
        let service = self.service()?;
        let oauth = self.oauth()?;
        Sweep::Every.start(service.clone(), oauth.clone());
        let assets = self.assets.clone();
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
            .workers(2);
            let server = match self.listen {
                Listen::Port(address) => {
                    tracing::info!(%address, "sign-in up");
                    server.bind(address)?
                }
                Listen::Socket(socket) => {
                    let _ = std::fs::remove_file(&socket);
                    let server = server.bind_uds(&socket)?;
                    // Owner and group (nginx's) only.
                    std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o660))?;
                    tracing::info!(socket = %socket.display(), "sign-in up");
                    server
                }
            };
            server.run().await
        })?;
        Ok(())
    }
}
