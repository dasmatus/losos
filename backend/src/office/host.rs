//! The Office folder host: `losos-office` over the folder
//! `losos.office.folder` names. From outside it answers GraphQL
//! (`backend/graphql-office/`) and the one route that takes pictures
//! (`kept.json`). nginx, the only one who can open the socket, names the
//! signed-in person in a header (`modules/office.nix`).

use super::actix::{self, Sessions};
use super::refusal::Refusal;
use super::store::DirStore;
use crate::cloud::graph::{Asker, Door, Endpoint};
use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer};
use std::future::ready;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// One folder everyone who may sign in shares.
pub struct Host {
    root: PathBuf,
}

impl Host {
    #[must_use]
    pub fn new(root: &Path) -> Host {
        Host {
            root: root.to_path_buf(),
        }
    }

    fn door() -> Door {
        Door::new(
            "/office/api",
            concat!(
                include_str!("../../graphql-office/folder.graphql"),
                include_str!("../../graphql-office/office-types.graphql"),
            ),
            include_str!("../../graphql-office/kept.json"),
        )
    }

    /// The folder is for whoever nginx names, and nobody else.
    fn person(req: &HttpRequest) -> Result<Asker, Box<HttpResponse>> {
        match actix::person(req) {
            Some(_) => Ok(Asker::Known),
            None => Err(Box::new(Refusal::signed_out())),
        }
    }

    /// Every route, as the GraphQL fields call them.
    fn inside(&self) -> impl Fn(&mut web::ServiceConfig) + Clone + Send + 'static {
        let folder = Arc::new(DirStore::new(&self.root));
        let sessions = web::Data::new(Sessions::new(folder.clone()));
        let folder = web::Data::from(folder);
        move |cfg: &mut web::ServiceConfig| {
            cfg.app_data(folder.clone())
                .app_data(sessions.clone())
                .route("/office/api/files", web::get().to(actix::files_handler))
                .route("/office/api/open", web::post().to(actix::open_handler))
                .route(
                    "/office/api/extensions",
                    web::get().to(|req, sessions: web::Data<Sessions>| {
                        ready(actix::Extensions::extensions_handler(&req, &sessions))
                    }),
                )
                .route(
                    "/office/api/import/prepare",
                    web::post().to(actix::prepare_handler),
                )
                .route(
                    "/office/api/import/create",
                    web::post().to(actix::create_handler),
                );
        }
    }

    /// What answers a request from outside, for the socket and for tests.
    pub fn configure(&self) -> impl Fn(&mut web::ServiceConfig) + Clone + Send + 'static {
        let (door, inside) = (Host::door(), self.inside());
        move |cfg: &mut web::ServiceConfig| {
            Endpoint::mount(cfg, door.clone(), Host::person, inside.clone());
            inside(cfg);
        }
    }

    /// Serve on `socket` until the process is told to stop.
    /// # Errors
    /// When the socket cannot be made or served.
    pub async fn serve(&self, socket: &Path) -> std::io::Result<()> {
        let _ = std::fs::remove_file(socket);
        let routes = self.configure();
        let server = HttpServer::new(move || App::new().configure(routes.clone()))
            .workers(1)
            .bind_uds(socket)?;
        std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o660))?;
        tracing::info!(root = %self.root.display(), "native office host up");
        server.run().await
    }
}
