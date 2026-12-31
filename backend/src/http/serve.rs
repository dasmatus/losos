//! Starting the admin API on its loopback port.

use crate::guard::{Audit, Throttle};
use crate::http::account::images::ProfileImages;
use crate::http::admin_token::AdminToken;
use crate::http::chat::git_events::GitEvents;
use crate::http::devices::marks::LoginMarks;
use crate::http::{Api, Routes};
use crate::io_backend::IoLosos;
use actix_web::{web, App, HttpServer};
use anyhow::Context;
use std::path::Path;

/// Starting the admin API on its loopback port.
pub struct AdminApi;

impl AdminApi {
    /// Default loopback port, unless `$LOSOS_ADMIN_PORT`.
    fn default_port() -> u16 {
        8082
    }

    /// Default token location; overridden by `$LOSOS_ADMIN_TOKEN_FILE`.
    fn default_token_file() -> &'static str {
        "/var/secrets/losos-admin-token"
    }

    /// How many threads answer requests.
    // Most handlers run their command on the worker's own thread, under the
    // state lock, so a slow command (crictl, vgs, a call to the edge) holds that
    // worker. actix starts one worker per core, a single one on a small box, and
    // answers 408 to any request whose head it has not read within five
    // seconds. A pane fires a dozen reads at once, so one slow command turned
    // the rest into 408s. More workers keep the reads from queueing behind it,
    // and a longer head timeout keeps a queued one from failing: only nginx
    // reaches this loopback port, and it gives up on slow clients itself.
    fn http_workers() -> usize {
        8
    }

    /// How long a request may wait for its head to be read ([`Self::http_workers`]).
    fn head_timeout() -> std::time::Duration {
        std::time::Duration::from_secs(120)
    }

    /// The port to bind, from `$LOSOS_ADMIN_PORT`.
    ///
    /// A malformed value is fatal on purpose. Falling back to the default would
    /// bind a port Nginx is not proxying to and report nothing, leaving an admin UI
    /// that is simply dead with no clue anywhere as to why.
    fn admin_port() -> anyhow::Result<u16> {
        let raw = match std::env::var("LOSOS_ADMIN_PORT") {
            Ok(raw) => raw,
            Err(std::env::VarError::NotPresent) => return Ok(Self::default_port()),
            Err(e) => return Err(anyhow::Error::new(e).context("LOSOS_ADMIN_PORT")),
        };
        let port: u16 = raw
            .trim()
            .parse()
            .with_context(|| format!("LOSOS_ADMIN_PORT is not a TCP port number: {raw:?}"))?;
        if port == 0 {
            anyhow::bail!("LOSOS_ADMIN_PORT is 0; nothing could reach an ephemeral port");
        }
        Ok(port)
    }

    /// Put the person who claimed the box in `losos-owner`, which a box claimed
    /// before the group existed lacks. nginx signs that group in to LosOS Cloud
    /// and LosOS Repos as the owner's own accounts (`modules/app-sign-in.nix`).
    /// A box with nobody yet, or no people file, has nothing to do.
    fn owner_in_owner_group(api: &Api) {
        use crate::losos::Losos;
        let owner = match api.backend.serialized(Losos::load_state) {
            Ok(state) => state.into_owner(),
            Err(e) => {
                tracing::warn!(error = %e, "could not read the owner from state.json");
                return;
            }
        };
        let Some(owner) = owner else { return };
        if !api.people.path().exists() {
            return;
        }
        if let Err(e) = api.people.ensure_group(&owner, crate::people::OWNER) {
            tracing::warn!(error = %e, owner = %owner, "could not put the owner in losos-owner");
        }
    }

    /// Serve the API, blocking: its own actix `System` on the calling thread.
    /// An admin API that failed to bind while the daemon stays up is invisible
    /// to systemd, so the caller treats any return as fatal.
    /// # Errors
    /// When the listener cannot bind or the server stops.
    pub fn serve(backend: IoLosos, plugins: crate::plugin::Runtime) -> anyhow::Result<()> {
        let port = Self::admin_port()?;
        let token_file = std::env::var("LOSOS_ADMIN_TOKEN_FILE")
            .unwrap_or_else(|_| Self::default_token_file().to_string());
        let token = AdminToken::ensure_token(Path::new(&token_file))?;
        crate::io_backend::scrub_backup_target_at_start();

        actix_web::rt::System::new().block_on(async move {
            let people = crate::people::People::from_env();
            let mail_domain = crate::people::People::mail_domain();
            if let Err(e) = people.give_addresses(&mail_domain) {
                tracing::warn!(error = ?e, "people's addresses could not be written");
            }
            // The Windows shares' accounts live on /run: written again at
            // every start.
            if let Err(e) = people.sync_windows() {
                tracing::warn!(error = ?e, "the Windows shares could not be written");
            }
            let login = crate::login::Login::from_env(people.path());
            let api = web::Data::new(Api {
                backend,
                token,
                throttle: Throttle::default(),
                passwords: Throttle::default(),
                guesses: Throttle::default(),
                audit: Audit,
                claims: std::sync::Mutex::new(crate::receipt::Receipts::default()),
                access: crate::access::Access::from_env(),
                port,
                builder: crate::builder::Builder::from_env(),
                people,
                mail_domain,
                companion: crate::companion::Companion::from_env(),
                directory: crate::directory::Directory::from_env(),
                login,
                share: crate::cloud_share::Share::default(),
                chat: crate::chat::Chat::from_env(),
                super_duper_secure: crate::super_duper_secure::Bridge::from_env()
                    .map(std::sync::Arc::new),
                repos_rooms: crate::repos_rooms::Rooms::from_env(),
                office_rooms: crate::office_rooms::Rooms::from_env(),
                tag: std::sync::Arc::new(crate::tag::Tag::from_env()),
                contacts: std::env::var("LOSOS_CLOUD_CONTACTS").is_ok_and(|v| v == "1"),
                mesh_people: crate::http::chat::mesh_people::MeshPeople::from_env(),
                mail: crate::mail::Mail::from_env(),
                mail_keys: crate::mail::Config::from_env().map(|c| {
                    let keys = crate::mail_pgp::Keys::from_env(c.domain());
                    keys.republish();
                    keys
                }),
                credentials: crate::credentials::from_env(),
                profiles: crate::profiles::Profiles::from_env(),
                roles: crate::roles::Presets::from_env(),
                moderation: crate::moderation::Moderation::from_env(),
                pictures: crate::pictures::Pictures::from_env(),
                image_jobs: tokio::sync::Semaphore::new(ProfileImages::image_jobs()),
                plugins,
                schizo: crate::schizo::Schizo::from_env(),
                image_copies: crate::vm_upload::cloud_copy::CloudCopies::default(),
            });
            api.plugins
                .set_host(std::sync::Arc::new(crate::plugin::PluginHost::new(
                    api.port,
                    api.token.clone(),
                )));
            let payload_cap = api
                .plugins
                .max_body()
                .max(crate::profiles::MAX_UPLOAD_BYTES)
                .max(crate::mail::Limit::Request.value());
            Self::owner_in_owner_group(&api);
            GitEvents::listen_for_git_events(&api);
            crate::http::tag_listen::TagThreads::start(&api);
            let repairs = crate::http::repairs::RepairRoutes::start(&api);
            LoginMarks::start_login_marks(api.clone());
            crate::http::chat::mesh_people::MeshPeople::start(api.clone());
            LoginMarks::sync_names_later(api.clone(), None);
            let server = HttpServer::new(move || {
                App::new()
                    .app_data(api.clone())
                    .app_data(repairs.clone())
                    // actix reads at most 256 KiB into `web::Bytes` by default.
                    // The cap is the largest `maxBody` a plugin route asks for,
                    // or a profile picture's; `PluginRoute::serve` and
                    // profiles.rs check their own limits.
                    .app_data(web::PayloadConfig::new(payload_cap))
                    .configure(Routes::store)
                    .configure(Routes::box_settings)
                    .configure(Routes::people)
                    .configure(Routes::windows)
                    .configure(Routes::devices)
                    .configure(Routes::market)
                    .configure(Routes::machines)
                    .configure(Routes::machine_images)
                    .configure(Routes::image_copies)
                    .configure(Routes::chat)
                    .configure(crate::http::repairs::RepairRoutes::add)
                    // Everything else is a plugin's, or nobody's (crate::plugin).
                    .default_service(web::route().to(crate::http::plugin_route::PluginRoute::serve))
            })
            .workers(Self::http_workers())
            .client_request_timeout(Self::head_timeout())
            .bind(("127.0.0.1", port))
            .with_context(|| format!("binding 127.0.0.1:{port}"))?;
            tracing::info!(port, "admin API listening on loopback");
            server.run().await.context("admin HTTP server")
        })
    }
}
