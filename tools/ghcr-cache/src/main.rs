//! `losos-ghcr-cache`: the hosted and on-box GHCR-backed Nix cache proxy.

#![forbid(unsafe_code)]

use std::{env, io};

use actix_web::web::Data;
use ghcr_cache_core::Config;
use listenfd::ListenFd;
use losos_ghcr_cache::{Cache, Page, Server};

#[actix_web::main]
async fn main() -> io::Result<()> {
    let config =
        Config::from_pairs(env::vars_os().filter_map(|(name, value)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        }));
    let listener = Server::listener(&config, &mut ListenFd::from_env())?;
    eprintln!(
        "losos-ghcr-cache: serving {} on http://{}/",
        config.repository(),
        listener.local_addr()?
    );
    let page = Page::read(config.page_dir())?;
    let cache = Cache::new(config).map_err(io::Error::other)?;
    Server::run(listener, Data::new(cache), Data::new(page))?.await
}
