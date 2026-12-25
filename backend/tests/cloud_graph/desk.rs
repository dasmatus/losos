//! A cloud with one person at it, asking as nginx lets them.

use actix_web::body::MessageBody;
use actix_web::dev::{Service, ServiceResponse};
use actix_web::test::{call_service, init_service, read_body, TestRequest};
use actix_web::App;
use losos_ctl::cloud::mesh::{self, dial::Dialer};
use losos_ctl::cloud::{server, Cloud, Config};
use losos_graph::Operations;
use serde_json::{json, Value};
use std::sync::Arc;

pub(crate) struct Desk {
    pub(crate) cloud: Arc<Cloud>,
    folder: tempfile::TempDir,
}

impl Desk {
    pub(crate) fn new() -> Desk {
        let folder = tempfile::tempdir().unwrap();
        let config = Config {
            knowledge_bases: true,
            ..Config::default()
        };
        let cloud = Arc::new(Cloud::open(folder.path(), config).unwrap());
        Desk { cloud, folder }
    }

    /// The same, on a box that shares with others.
    pub(crate) fn in_a_mesh() -> Desk {
        let desk = Desk::new();
        let options = mesh::Options {
            name: "here".into(),
            dir: desk.folder.path().join(".mesh"),
            dialer: Dialer::default(),
            networked: true,
        };
        mesh::start(&desk.cloud, options).unwrap();
        desk
    }

    /// Every field of both APIs, each with the document that asks for all of it.
    pub(crate) fn operations() -> Operations {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/");
        let mut text = String::new();
        for folder in ["graphql-cloud", "graphql-kb"] {
            for file in std::fs::read_dir(format!("{root}{folder}")).unwrap() {
                let file = file.unwrap();
                let name = file.file_name().into_string().unwrap();
                // A link is a file of the other folder, read there.
                if name.ends_with(".graphql") && !file.file_type().unwrap().is_symlink() {
                    text += &std::fs::read_to_string(file.path()).unwrap();
                }
            }
        }
        Operations::parse(&text).unwrap()
    }

    /// The HTTP status and the body of `request`, as `login` or as nobody.
    pub(crate) async fn send(&self, login: Option<&str>, request: TestRequest) -> (u16, String) {
        let routes = server::configure(self.cloud.clone(), true);
        let app = init_service(App::new().configure(routes)).await;
        Desk::through(&app, login, request).await
    }

    async fn through<Body: MessageBody>(
        app: &impl Service<
            actix_http::Request,
            Response = ServiceResponse<Body>,
            Error = actix_web::Error,
        >,
        login: Option<&str>,
        request: TestRequest,
    ) -> (u16, String) {
        let mut request = request.insert_header(("host", "box.local"));
        if let Some(login) = login {
            request = request
                .insert_header(("x-losos-cloud-user", login))
                .insert_header(("x-losos-cloud-login", login))
                .insert_header(("x-losos-cloud-name", "Eva Kováčová"));
        }
        let answer = call_service(app, request.to_request()).await;
        let status = answer.status().as_u16();
        let body = read_body(answer).await;
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    /// What the endpoint answers `field`, errors and all.
    pub(crate) async fn answer(&self, login: Option<&str>, field: &str, variables: Value) -> Value {
        let operations = Desk::operations();
        let operation = operations
            .get(field)
            .unwrap_or_else(|| panic!("no field {field}"));
        let endpoint = if field.starts_with("site") {
            "/kb/api/graphql"
        } else {
            "/cloud/api/graphql"
        };
        let asked = json!({ "query": operation.document, "variables": variables });
        let request = TestRequest::post().uri(endpoint).set_json(asked);
        let (status, body) = self.send(login, request).await;
        assert_eq!(status, 200, "{field}: {body}");
        serde_json::from_str(&body).unwrap()
    }

    /// `field`, asked by eva for everything it has.
    pub(crate) async fn ask(&self, field: &str, variables: Value) -> Value {
        let mut answer = self.answer(Some("eva"), field, variables).await;
        assert_eq!(answer["errors"], Value::Null, "{field}: {answer}");
        answer["data"][field].take()
    }

    /// The status and the code eva is refused with.
    pub(crate) async fn refused(&self, field: &str, variables: Value) -> (u64, String) {
        let answer = self.answer(Some("eva"), field, variables).await;
        let why = &answer["errors"][0]["extensions"];
        let code = why["code"].as_str().unwrap_or_default().to_string();
        (why["status"].as_u64().unwrap_or_default(), code)
    }

    /// Puts a file into eva's home and returns its id.
    pub(crate) async fn put(&self, path: &str, bytes: impl Into<actix_web::web::Bytes>) -> i64 {
        let path: String = url::form_urlencoded::byte_serialize(path.as_bytes()).collect();
        let request = TestRequest::put()
            .uri(&format!("/cloud/api/files/content?path={path}"))
            .set_payload(bytes);
        let (status, body) = self.send(Some("eva"), request).await;
        assert!((200..300).contains(&status), "{status} {body}");
        let entry: Value = serde_json::from_str(&body).unwrap();
        entry["id"].as_i64().unwrap()
    }
}
