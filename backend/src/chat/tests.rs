//! Tests of chat over a homeserver in memory: a chat with one, the people
//! file and LosOS Login beside it.

mod accounts;
mod fake;
mod fake_rooms;
mod flights;
mod rooms;
mod sessions;
mod sso;
mod tickets;
mod token;

use std::sync::Arc;

use losos_chat_core::chat::SignedIn;
use serde_json::json;

use super::*;
use fake::Fake;

/// What the tests' box is set up with.
#[derive(Clone, Copy)]
enum Known {
    /// The application service's token.
    ServiceToken,
    /// The part after the colon in every user ID.
    Server,
}

impl Known {
    fn text(self) -> &'static str {
        match self {
            Known::ServiceToken => "as-token",
            Known::Server => "mattbox.local",
        }
    }
}

/// One of the two servers, which the chat and the test both hold.
struct Shared<T>(Arc<T>);

struct Gate(Mutex<SignedIn>);
impl LoginGate for Shared<Gate> {
    fn ask(&self, _: &Asked) -> Result<SignedIn, ChatError> {
        Ok(self.0 .0.lock().unwrap().clone())
    }
}

struct Rig {
    chat: Chat,
    hs: Arc<Fake>,
    gate: Arc<Gate>,
    dir: assert_fs::TempDir,
    people: crate::people::People,
}

/// The box's own settings, over the files in `dir`.
fn config(dir: &assert_fs::TempDir) -> Config {
    let server = Known::Server.text();
    Config::build()
        .settings(Settings::from_values("127.0.0.1:8008", server, None, None))
        .as_token_file(dir.path().join("as_token"))
        .page_devices(Some(dir.path().join("page-devices.json")))
        .done()
}

fn rig() -> Rig {
    let dir = assert_fs::TempDir::new().unwrap();
    std::fs::write(
        dir.path().join("as_token"),
        format!("{}\n", Known::ServiceToken.text()),
    )
    .unwrap();
    let hs = Arc::new(Fake::default());
    let gate = Arc::new(Gate(Mutex::new(None)));
    let config = config(&dir);
    let chat = Chat::new(
        config,
        Box::new(Shared(hs.clone())),
        Box::new(Shared(gate.clone())),
    );
    let people = crate::people::People::new(dir.path().join("users.yml"), None);
    Rig {
        chat,
        hs,
        gate,
        dir,
        people,
    }
}

fn person(name: &str, display: &str, groups: &[&str]) -> crate::people::Person {
    crate::people::Person::build()
        .name(name.into())
        .display_name(display.into())
        .groups(
            groups
                .iter()
                .map(std::string::ToString::to_string)
                .collect(),
        )
        .done()
}

fn add(people: &crate::people::People, name: &str) {
    let groups: &[&str] = if name == "matus" {
        &[crate::people::ADMINS]
    } else {
        &[]
    };
    // A fresh password per run: these tests never sign in with it.
    let random = crate::io_backend::random_bytes::<12>().expect("random bytes");
    let hex: String = random.iter().fold(String::new(), |mut out, b| {
        let _ = std::fmt::Write::write_fmt(&mut out, format_args!("{b:02x}"));
        out
    });
    let secret = crate::setup::Secret::new(&hex);
    people
        .add(name, name, "", &secret, groups)
        .expect("person added");
}

fn asked() -> Asked {
    Asked::build()
        .cookie(Some("losos_session=abc".into()))
        .original_url("https://mattbox.local/_matrix/client/v3/sync".into())
        .original_method("GET".into())
        .forwarded_for("192.168.1.2".into())
        .done()
}
