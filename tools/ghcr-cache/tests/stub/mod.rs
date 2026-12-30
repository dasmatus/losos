//! A registry with one artifact that behaves like GHCR.

mod built_page;
mod proxy;

use std::{net::TcpListener, thread};

use actix_web::{http::header, rt, web, App, HttpRequest, HttpResponse, HttpServer};

pub(crate) use proxy::Proxy;

pub(crate) struct Stub;

impl Stub {
    pub(crate) fn hash() -> String {
        "a".repeat(32)
    }

    /// A path whose manifest the registry fails to serve.
    pub(crate) fn broken() -> String {
        "b".repeat(32)
    }

    /// A path only cache.nixos.org has.
    pub(crate) fn upstream() -> String {
        "f".repeat(32)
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
        if path == format!("/{}.narinfo", Self::upstream()) {
            return HttpResponse::Ok().finish();
        }
        if path.ends_with(".narinfo") {
            return HttpResponse::NotFound().finish();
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
