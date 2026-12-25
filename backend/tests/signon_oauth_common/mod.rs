//! What the OAuth suites start from: the box's four clients, lososd's
//! secret made fresh on every run, and people with sessions at the levels
//! a test asks for.

use actix_web::web;
use losos_ctl::people::People;
use losos_ctl::setup::validate_password;
use losos_ctl::signon::oauth::clients::ClientsFile;
use losos_ctl::signon::oauth::codes::Opaque;
use losos_ctl::signon::oauth::store::Grants;
use losos_ctl::signon::oauth::Oauth;
use losos_ctl::signon::rules::Level;
use losos_ctl::signon::service::Service;
use losos_ctl::signon::store::Store;
use losos_ctl::signon::token::Token;
use serde_json::json;

/// One person on the box: name, groups, and the level of their session.
#[derive(losos_fields::Fields)]
#[fields(names(value0, value1, value2), new)]
pub(crate) struct Someone<'a>(&'a str, &'a [&'a str], Level);

/// The box: the provider, the sign-in service, lososd's secret, and one
/// session token per person, in the order given.
#[derive(losos_fields::Fields)]
#[fields(get(oauth, service, sessions))]
pub(crate) struct Fixture {
    oauth: web::Data<Oauth>,
    service: web::Data<Service>,
    secret: String,
    sessions: Vec<Token>,
}

impl Fixture {
    pub(crate) fn on(dir: &tempfile::TempDir, people: &[Someone<'_>]) -> Fixture {
        let file = People::new(dir.path().join("users.yml"), None);
        let store = Store::memory().expect("store");
        let mut sessions = Vec::new();
        for Someone(name, groups, level) in people {
            let password = Self::random_password();
            let secret = validate_password(&password).expect("valid");
            file.add(name, name, "", &secret, groups).expect("add");
            sessions.push(store.begin(name, *level, false, now()).expect("session"));
        }
        let secret = Token::fresh(&losos_ctl::ring_crypto::RingCrypto)
            .expect("random")
            .expose()
            .to_owned();
        let digest = dir.path().join("lososd.digest");
        std::fs::write(&digest, Opaque::digest(&secret)).expect("digest");
        let clients = json!({ "clients": [
            { "id": "losos-companion", "name": "LosOS companion",
              "grants": ["urn:ietf:params:oauth:grant-type:device_code", "refresh_token",
                         "urn:ietf:params:oauth:grant-type:token-exchange"],
              "scopes": ["openid", "profile", "offline_access"],
              "access_seconds": 3600, "refresh_seconds": 2_592_000 },
            { "id": "losos-tui", "name": "LosOS terminal", "web_session": true,
              "vouches_for": ["losos-companion"],
              "grants": ["urn:ietf:params:oauth:grant-type:device_code", "refresh_token"],
              "scopes": ["openid", "profile", "offline_access"],
              "access_seconds": 3600, "refresh_seconds": 2_592_000 },
            { "id": "losos-backups", "name": "LosOS Desktop backups",
              "grants": ["urn:ietf:params:oauth:grant-type:device_code"],
              "scopes": ["openid", "profile"], "access_seconds": 600 },
            { "id": "lososd", "name": "lososd", "introspect": true,
              "secret_digest_file": digest },
        ]});
        let clients = ClientsFile::parse(&clients.to_string()).expect("clients");
        let oauth = Oauth::new(
            clients,
            Grants::memory().expect("grants"),
            People::new(dir.path().join("users.yml"), None),
        );
        Fixture {
            oauth: web::Data::new(oauth),
            service: web::Data::new(Service::new(file, store)),
            secret,
            sessions,
        }
    }

    fn random_password() -> String {
        loop {
            let token = Token::fresh(&losos_ctl::ring_crypto::RingCrypto).expect("random");
            if validate_password(token.expose()).is_ok() {
                return token.expose().to_owned();
            }
        }
    }

    /// lososd's `Authorization` header.
    pub(crate) fn basic(&self) -> String {
        use base64::Engine;
        let pair = format!("lososd:{}", self.secret);
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(pair)
        )
    }
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs()
}
