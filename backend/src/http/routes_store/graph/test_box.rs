//! The admin API on a real port, in the test's own process, for what the
//! binary's tests (`tests/graphql.rs`) cannot set up from outside.

use std::sync::Arc;

use actix_web::{web, App, HttpServer};
use serde_json::{json, Value};

use super::super::super::{plugin_route, Api, Audit, Routes, Throttle};
use crate::io_backend::{IoLosos, Paths};

pub(in crate::http) mod joined;

/// A running one.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(in crate::http) struct TestBox {
    port: u16,
    dir: std::path::PathBuf,
    api: web::Data<Api>,
}

impl Drop for TestBox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl TestBox {
    /// One whose `state.json` is `state`, its backend first seen by `prepare`.
    pub(in crate::http) fn start(
        name: &str,
        state: &Value,
        prepare: impl FnOnce(&IoLosos),
    ) -> TestBox {
        let dir = std::env::temp_dir().join(format!("losos-graph-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("state.json"), state.to_string()).unwrap();
        let backend = IoLosos::new(
            Paths::from_env()
                .with_state_dir(dir.clone())
                .with_overrides_file(dir.join("overrides.nix"))
                .with_config_dir(dir.join("config")),
        );
        prepare(&backend);
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let api = web::Data::new(TestBox::api_on(&dir, backend, port));
        let shared = api.clone();
        let server = HttpServer::new(move || {
            App::new()
                .app_data(shared.clone())
                .configure(Routes::store)
                .configure(Routes::box_settings)
                .configure(Routes::people)
                .configure(Routes::windows)
                .configure(Routes::devices)
                .configure(Routes::market)
                .configure(Routes::chat)
                .default_service(web::route().to(plugin_route::PluginRoute::serve))
        });
        // As lososd has it: a check of a password holds a worker for seconds.
        let server = server
            .client_request_timeout(std::time::Duration::from_secs(120))
            .workers(2);
        actix_web::rt::spawn(server.listen(listener).unwrap().run());
        TestBox { port, dir, api }
    }

    fn api_on(dir: &std::path::Path, backend: IoLosos, port: u16) -> Api {
        let mut people = crate::people::People::new(dir.join("users.yml"), None);
        people.set_headers(true);
        people.share_with_windows(dir);
        let login = crate::login::Login::from_env(people.path());
        let moderation = crate::moderation::Moderation::new(
            dir.join("moderation.json"),
            dir.join("moderation.log"),
        );
        Api {
            backend,
            token: "0".repeat(64),
            throttle: Throttle::default(),
            passwords: Throttle::default(),
            guesses: Throttle::default(),
            audit: Audit,
            claims: std::sync::Mutex::default(),
            access: crate::access::Access::Broken("not in this test".to_string()),
            port,
            builder: crate::builder::Builder::from_env(),
            people,
            mail_domain: crate::people::MailDomain::new("box.home.arpa"),
            companion: crate::companion::Companion::from_env(),
            directory: crate::directory::Directory::new(dir.join("directory.json")),
            login,
            share: crate::cloud_share::Share::default(),
            chat: crate::chat::Chat::from_env(),
            super_duper_secure: None,
            repos_rooms: crate::repos_rooms::Rooms::at(dir.join("repos-rooms.json")),
            office_rooms: crate::office_rooms::Rooms::at(dir.join("office-rooms.json")),
            contacts: false,
            mesh_people: crate::http::chat::mesh_people::MeshPeople::from_env(),
            mail: crate::mail::Mail::from_env(),
            mail_keys: None,
            credentials: crate::credentials::from_env(),
            profiles: crate::profiles::Profiles::new(dir.join("profiles")),
            roles: crate::roles::Presets::new(dir.join("roles.json")),
            moderation,
            pictures: crate::pictures::Pictures::new(dir.join("pictures.json")),
            image_jobs: tokio::sync::Semaphore::new(1),
            tag: Arc::new(crate::tag::Tag::new(dir.join("tag.json"))),
            plugins: crate::plugin::Runtime::empty(crate::plugin::HOST_NAME).unwrap(),
            schizo: crate::schizo::Schizo::new(dir.join("schizo.json")),
            image_copies: crate::vm_upload::cloud_copy::CloudCopies::default(),
        }
    }

    /// `query` by POST; the status and the JSON answered.
    pub(super) async fn ask(&self, headers: &[(String, String)], query: &str) -> (u16, Value) {
        self.send(headers, "/api/graphql", &json!({ "query": query }))
            .await
    }

    /// `body` posted to `path`; the status and the JSON answered.
    pub(in crate::http) async fn send(
        &self,
        headers: &[(String, String)],
        path: &str,
        body: &Value,
    ) -> (u16, Value) {
        let hop = crate::access::Hop::build()
            .port(self.port)
            .admin_token(None)
            .remote("127.0.0.1")
            .person(None)
            .passed(headers)
            .terminal(false)
            .done();
        let payload = body.to_string();
        let call = crate::access::RawCall::build()
            .method("POST")
            .path(path)
            .content_type(Some("application/json"))
            .payload(payload.as_bytes())
            .done();
        let patience = std::time::Duration::from_secs(60);
        let answer = hop.send_within(&call, patience).await.unwrap();
        (answer.status(), answer.json_or_text())
    }
}
