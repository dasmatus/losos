//! The binary-cache HTTP server.

use std::{io, net::TcpListener, time::Duration};

use actix_web::{
    dev,
    http::{header, Method},
    middleware::DefaultHeaders,
    rt,
    web::{self, Data},
    App, HttpRequest, HttpResponse, HttpServer,
};
use ghcr_cache_core::{Config, Counter, Route};
use listenfd::ListenFd;

use crate::{
    cache::{AskAgain, Cache},
    nar::NarRequest,
    page::Page,
};

/// Serves the cache protocol.
pub struct Server;

impl Server {
    /// The socket systemd passed, or a new one on the configured address.
    ///
    /// # Errors
    /// Returns an error when the passed socket is no TCP listener or the
    /// address cannot be taken.
    pub fn listener(config: &Config, passed: &mut ListenFd) -> io::Result<TcpListener> {
        match passed.take_tcp_listener(0)? {
            Some(listener) => Ok(listener),
            None => TcpListener::bind((config.host(), config.port())),
        }
    }

    /// Starts answering on `listener`. The result runs until it is stopped.
    ///
    /// # Errors
    /// Returns an error when the listener cannot be used.
    pub fn run(
        listener: TcpListener,
        cache: Data<Cache>,
        page: Data<Page>,
    ) -> io::Result<dev::Server> {
        let version = cache.config().server_version().to_string();
        let server = HttpServer::new(move || {
            App::new()
                .app_data(cache.clone())
                .app_data(page.clone())
                .wrap(DefaultHeaders::new().add((header::SERVER, version.clone())))
                .default_service(web::to(Server::answer))
        });
        Ok(server
            // One thread is plenty: nothing here waits on it, and the
            // hosted proxy has a tenth of a CPU.
            .workers(1)
            .keep_alive(Duration::from_secs(75))
            .shutdown_timeout(10)
            .listen(listener)?
            .run())
    }

    /// A proxy that was given no page still shows its totals.
    fn without_page(path: &str) -> HttpResponse {
        if path != "index.html" {
            return Self::missing();
        }
        HttpResponse::Found()
            .insert_header((header::LOCATION, "/stats.json"))
            .finish()
    }

    pub(crate) fn missing() -> HttpResponse {
        HttpResponse::NotFound()
            .content_type("text/plain; charset=utf-8")
            .body("not found\n")
    }

    /// Nix repeats a request answered 503, and takes a 404 as final.
    pub(crate) fn ask_again() -> HttpResponse {
        HttpResponse::ServiceUnavailable()
            .insert_header((header::RETRY_AFTER, "2"))
            .content_type("text/plain; charset=utf-8")
            .body("the registry did not answer\n")
    }

    async fn answer(request: HttpRequest, cache: Data<Cache>, page: Data<Page>) -> HttpResponse {
        let head_only = request.method() == Method::HEAD;
        if !head_only && request.method() != Method::GET {
            return HttpResponse::MethodNotAllowed().finish();
        }
        match Route::parse(request.path()) {
            Route::Index => HttpResponse::Found()
                .insert_header((header::LOCATION, "/stats"))
                .finish(),
            Route::CacheInfo => {
                cache.count(Counter::CacheInfo);
                HttpResponse::Ok()
                    .content_type("text/x-nix-cache-info")
                    .body(cache.config().cache_info_body())
            }
            Route::Page(path) => page
                .answer(&request, path)
                .unwrap_or_else(|| Self::without_page(path)),
            Route::StatsJson => HttpResponse::Ok()
                .content_type("application/json; charset=utf-8")
                .body(cache.stats_json()),
            Route::NarInfo(hash) => Self::narinfo(&cache, hash).await,
            Route::Nar { hash, nar_name } => {
                NarRequest::new(hash, nar_name, head_only)
                    .answer(&cache)
                    .await
            }
            Route::NotFound => {
                cache.count(Counter::NotFound);
                Self::missing()
            }
        }
    }

    async fn narinfo(cache: &Data<Cache>, hash: &str) -> HttpResponse {
        let (counter, response) = match cache.artifact(hash).await {
            Ok(Some(artifact)) => (
                Counter::NarInfoHit,
                HttpResponse::Ok()
                    .content_type("text/x-nix-narinfo")
                    .body(artifact.narinfo().to_string()),
            ),
            Ok(None) => {
                let (cache, hash) = (cache.clone(), hash.to_string());
                rt::spawn(async move { cache.count_absent(&hash).await });
                return Self::missing();
            }
            Err(AskAgain) => (Counter::NarInfoError, Self::ask_again()),
        };
        cache.count(counter);
        response
    }
}
