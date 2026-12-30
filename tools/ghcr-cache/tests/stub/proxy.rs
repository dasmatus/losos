//! The real proxy on a stub registry, and a client to ask it.

use std::{net::TcpListener, thread, time::Duration};

use actix_web::{rt, web::Data};
use ghcr_cache_core::Config;
use losos_ghcr_cache::{Cache, Server};
use reqwest::{redirect::Policy, Client, Response};

use super::{built_page::BuiltPage, Stub};

/// A running proxy and a client that follows no redirect.
pub(crate) struct Proxy {
    address: String,
    client: Client,
}

impl Proxy {
    pub(crate) fn over_stub(redirect: &str) -> Proxy {
        Proxy::over(&Stub::start_registry(), redirect)
    }

    pub(crate) fn over(registry: &str, redirect: &str) -> Proxy {
        let config = Config::from_pairs(
            [
                ("LOSOS_GHCR_CACHE_REGISTRY_URL", registry),
                ("LOSOS_GHCR_CACHE_UPSTREAM_URL", registry),
                ("LOSOS_GHCR_CACHE_REGISTRY_TIMEOUT", "1"),
                ("LOSOS_GHCR_CACHE_REDIRECT", redirect),
            ]
            .map(|(name, value)| (name.to_string(), value.to_string())),
        );
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the proxy");
        let address = listener.local_addr().expect("the proxy's address");
        let page = Data::new(BuiltPage::read(address.port()));
        let cache = Data::new(Cache::new(config).expect("a cache"));
        thread::spawn(move || {
            rt::System::new().block_on(async {
                Server::run(listener, cache, page)
                    .expect("run the proxy")
                    .await
            })
        });
        let client = Client::builder()
            .redirect(Policy::none())
            .no_proxy()
            .build()
            .expect("a client");
        Proxy {
            address: format!("http://{address}"),
            client,
        }
    }

    pub(crate) async fn get(&self, path: &str) -> Response {
        let request = self.client.get(format!("{}{path}", self.address));
        request.send().await.expect("an answer")
    }

    pub(crate) async fn head(&self, path: &str) -> Response {
        let request = self.client.head(format!("{}{path}", self.address));
        request.send().await.expect("an answer")
    }

    pub(crate) async fn stats(&self) -> String {
        let answer = self.get("/stats.json").await;
        answer.text().await.expect("the totals")
    }

    /// The totals once they hold `part`: a path that is not published is
    /// counted after its answer.
    pub(crate) async fn stats_with(&self, part: &str) -> String {
        for _wait in 0..100 {
            let totals = self.stats().await;
            if totals.contains(part) {
                return totals;
            }
            rt::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("{part} never came: {}", self.stats().await);
    }
}
