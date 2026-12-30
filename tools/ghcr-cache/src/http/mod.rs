//! The binary-cache HTTP server: one thread per connection.

use std::{net::TcpStream, sync::Arc, thread, time::Duration};

use ghcr_cache_core::Route;

use crate::{cache::Cache, listener::Listener};

mod reply;

/// Serves the cache protocol until the process ends.
pub struct HttpServer;

impl HttpServer {
    /// Accepts forever; each connection runs on its own small thread.
    pub fn serve(listener: &Listener, cache: &Arc<Cache>) -> ! {
        loop {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let shared_cache = Arc::clone(cache);
                    let spawned = thread::Builder::new()
                        .name("ghcr-http".to_string())
                        .stack_size(2 * 1024 * 1024)
                        .spawn(move || HttpServer::handle(stream, &shared_cache));
                    if let Err(error) = spawned {
                        eprintln!("losos-ghcr-cache: cannot start a connection thread: {error}");
                    }
                }
                Err(error) => {
                    eprintln!("losos-ghcr-cache: accept failed: {error}");
                    thread::sleep(Duration::from_millis(10));
                }
            }
        }
    }

    /// One request: read its head, dispatch it, log it, let the client go.
    fn handle(mut stream: TcpStream, cache: &Cache) {
        let _timeout = stream.set_read_timeout(Some(Duration::from_secs(60)));
        let _nodelay = stream.set_nodelay(true);
        let Some(head) = reply::read_head(&mut stream) else {
            return;
        };
        let mut words = head.split_whitespace();
        let method = words.next().unwrap_or_default().to_string();
        let target = words.next().unwrap_or_default().to_string();
        let status = if method == "GET" || method == "HEAD" {
            HttpServer::dispatch(&mut stream, cache, &target, method == "HEAD")
        } else {
            reply::respond_bytes(
                &mut stream,
                false,
                404,
                "text/plain; charset=utf-8",
                b"not found\n",
                cache,
            )
        };
        eprintln!("losos-ghcr-cache: \"{method} {target} HTTP/1.1\" {status} -");
    }

    /// Routes one target. Returns the status it answered.
    fn dispatch(stream: &mut TcpStream, cache: &Cache, target: &str, head_only: bool) -> u16 {
        match Route::parse(target) {
            Route::Index => reply::respond_redirect(stream, head_only, "/stats", cache),
            Route::CacheInfo => {
                cache.stats().mark_cache_info();
                let body = cache.config().cache_info_body();
                reply::respond_bytes(
                    stream,
                    head_only,
                    200,
                    "text/x-nix-cache-info",
                    body.as_bytes(),
                    cache,
                )
            }
            Route::Stats => {
                cache.stats().mark_stats_page();
                let body = cache.stats().render_html(cache);
                reply::respond_bytes(
                    stream,
                    head_only,
                    200,
                    "text/html; charset=utf-8",
                    body.as_bytes(),
                    cache,
                )
            }
            Route::StatsJson => {
                let body = cache.stats().render_json(cache);
                reply::respond_bytes(
                    stream,
                    head_only,
                    200,
                    "application/json; charset=utf-8",
                    body.as_bytes(),
                    cache,
                )
            }
            Route::NarInfo(hash) => {
                let was_cached = cache.cached_artifact(&hash);
                if !cache.fetch_artifact(&hash) {
                    cache.stats().mark_narinfo_miss();
                    return reply::respond_bytes(
                        stream,
                        head_only,
                        404,
                        "text/plain; charset=utf-8",
                        b"cache miss\n",
                        cache,
                    );
                }
                if was_cached {
                    cache.stats().mark_narinfo_hit();
                } else {
                    cache.stats().mark_narinfo_miss();
                }
                match std::fs::read(cache.narinfo_file(&hash)) {
                    Ok(body) => reply::respond_bytes(
                        stream,
                        head_only,
                        200,
                        "text/x-nix-narinfo",
                        &body,
                        cache,
                    ),
                    Err(_) => reply::respond_bytes(
                        stream,
                        head_only,
                        404,
                        "text/plain; charset=utf-8",
                        b"not found\n",
                        cache,
                    ),
                }
            }
            Route::Nar { hash, nar_name } => {
                let status = reply::serve_nar(stream, cache, &hash, &nar_name, head_only);
                if status == 200 {
                    cache.stats().mark_nar_hit();
                } else {
                    cache.stats().mark_nar_miss();
                }
                status
            }
            Route::NotFound => {
                cache.stats().mark_not_found();
                reply::respond_bytes(
                    stream,
                    head_only,
                    404,
                    "text/plain; charset=utf-8",
                    b"not found\n",
                    cache,
                )
            }
        }
    }
}
