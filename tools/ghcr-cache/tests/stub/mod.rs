//! A registry with one artifact that behaves like GHCR, and a proxy on it.

mod built_page;

use std::{net::TcpListener, thread};

use actix_web::{
    http::header,
    rt,
    web::{self, Data},
    App, HttpRequest, HttpResponse, HttpServer,
};
use ghcr_cache_core::Config;
use losos_ghcr_cache::{Cache, Server};
use reqwest::{redirect::Policy, Client, Response};

use built_page::BuiltPage;

pub(crate) struct Stub;

impl Stub {
    pub(crate) fn hash() -> String {
        "a".repeat(32)
    }

    /// A path whose manifest the registry fails to serve.
    pub(crate) fn broken() -> String {
        "b".repeat(32)
    }

    pub(crate) fn nar_name() -> String {
        format!("{}.nar.zst", "c".repeat(52))
    }

    pub(crate) fn nar() -> &'static [u8] {
        b"fake-nar-bytes16"
    }

    pub(crate) fn narinfo_path() -> String {
        format!("/{}.narinfo", Self::hash())
    }

    pub(crate) fn nar_path() -> String {
        format!("/nar/{}/{}", Self::hash(), Self::nar_name())
    }

    fn digest(digit: &str) -> String {
        format!("sha256:{}", digit.repeat(64))
    }

    fn manifest() -> String {
        format!(
            r#"{{"schemaVersion":2,"layers":[
              {{"digest":"{}","size":90,"annotations":{{"org.opencontainers.image.title":"{}.narinfo"}}}},
              {{"digest":"{}","size":16,"annotations":{{"org.opencontainers.image.title":"{}"}}}}]}}"#,
            Self::digest("1"),
            Self::hash(),
            Self::digest("2"),
            Self::nar_name()
        )
    }

    fn authorized(request: &HttpRequest) -> bool {
        request
            .headers()
            .get(header::AUTHORIZATION)
            .is_some_and(|value| value == "Bearer test-token")
    }

    fn registry(request: &HttpRequest) -> HttpResponse {
        let host = request.connection_info().host().to_string();
        let path = request.path();
        if path == "/token" {
            return HttpResponse::Ok().body(r#"{"token":"test-token"}"#);
        }
        if path == "/storage/nar" {
            // Real storage refuses the registry's token beside its own.
            return if Self::authorized(request) {
                HttpResponse::BadRequest().finish()
            } else {
                HttpResponse::Ok().body(Self::nar())
            };
        }
        if !Self::authorized(request) {
            let challenge =
                format!(r#"Bearer realm="http://{host}/token",service="stub",scope="pull""#);
            return HttpResponse::Unauthorized()
                .insert_header((header::WWW_AUTHENTICATE, challenge))
                .finish();
        }
        let base = "/v2/dasmatus/losos/nix-cache";
        match path.strip_prefix(base).unwrap_or_default() {
            tag if tag == format!("/manifests/{}", Self::hash()) => {
                HttpResponse::Ok().body(Self::manifest())
            }
            tag if tag == format!("/manifests/{}", Self::broken()) => {
                HttpResponse::TooManyRequests().finish()
            }
            blob if blob == format!("/blobs/{}", Self::digest("1")) => HttpResponse::Ok().body(
                format!("StorePath: /nix/store/x\nURL: nar/{}\n", Self::nar_name()),
            ),
            blob if blob == format!("/blobs/{}", Self::digest("2")) => Self::storage(&host),
            _ => HttpResponse::NotFound().finish(),
        }
    }

    async fn answer(request: HttpRequest) -> HttpResponse {
        std::future::ready(Self::registry(&request)).await
    }

    /// Storage of its own, as GHCR keeps blobs.
    fn storage(host: &str) -> HttpResponse {
        let port = host.rsplit(':').next().unwrap_or_default();
        let address = format!("http://localhost:{port}/storage/nar");
        HttpResponse::TemporaryRedirect()
            .insert_header((header::LOCATION, address))
            .finish()
    }

    fn start_registry() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the registry");
        let address = listener.local_addr().expect("the registry's address");
        thread::spawn(move || {
            rt::System::new().block_on(async {
                HttpServer::new(|| App::new().default_service(web::to(Stub::answer)))
                    .workers(1)
                    .listen(listener)
                    .expect("listen as the registry")
                    .run()
                    .await
            })
        });
        format!("http://{address}")
    }
}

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
}
