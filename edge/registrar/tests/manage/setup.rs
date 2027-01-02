//! The first-time setup end to end: the code in the file the screen reads
//! makes the first admin, once, and hands over the manage key.

use serde_json::{json, Value};

use super::super::common::Edge;
use super::super::{get, key, start};
use super::phone::Phone;

/// An edge nobody has set up.
struct New {
    edge: Edge,
}

impl New {
    async fn start() -> Self {
        let edge = start(None, None).await;
        Self { edge }
    }

    /// What the screen shows, while there is something to show.
    fn screen(&self) -> Option<String> {
        let code = std::fs::read_to_string(self.edge.dir().join("setup-code"));
        code.ok().map(|code| code.trim().to_string())
    }

    async fn post(&self, path: &str, body: Value) -> (u16, Value) {
        let url = format!("{}/manage/api/{path}", self.edge.base());
        let said = self.edge.client().post(url).json(&body).send().await;
        let said = said.unwrap();
        (
            said.status().as_u16(),
            said.json().await.unwrap_or_default(),
        )
    }

    async fn set_up(&self, code: &str, name: &str) -> (u16, Value) {
        let first = json!({ "code": code, "name": name, "password": "Correct-horse-42" });
        self.post("setup", first).await
    }

    async fn form(&self) -> String {
        get(&self.edge, "/manage/api/sign-in", None).await.1
    }
}

#[tokio::test]
async fn the_code_on_the_screen_makes_the_first_admin_once() {
    let new = New::start().await;
    assert_eq!(
        new.form().await,
        r#"{"named":false,"setup":true,"boxes":[]}"#
    );
    let code = new.screen().unwrap();
    let typed = code.to_lowercase().replace('-', " ");
    assert_eq!(
        new.post("setup/code", json!({ "code": typed })).await.0,
        204
    );

    let (status, begun) = new.set_up(&code, "eva").await;
    assert_eq!(status, 200, "{begun}");
    assert_eq!(begun["key"], key(&new.edge));
    let phone = Phone::with(begun["app"]["secret"].as_str().unwrap());
    let typed = json!({ "ticket": begun["ticket"], "code": phone.code() });
    let (status, said) = new.post("sign-in/code", typed).await;
    assert_eq!((status, &said["name"]), (200, &json!("eva")), "{said}");
    let session = said["token"].as_str().unwrap();
    assert_eq!(
        get(&new.edge, "/manage/api/boxes", Some(session)).await.0,
        200
    );

    assert_eq!(new.screen(), None);
    assert_eq!(
        new.form().await,
        r#"{"named":true,"setup":false,"boxes":[]}"#
    );
    let (status, late) = new.set_up(&code, "adam").await;
    assert_eq!((status, &late["key"]), (409, &Value::Null));
}

#[tokio::test]
async fn being_first_on_the_network_is_not_enough() {
    let new = New::start().await;
    let (status, said) = new.set_up("2222-2222", "mallory").await;
    assert_eq!((status, &said["key"]), (403, &Value::Null));
    let code = new.screen().unwrap();
    assert_eq!(new.post("setup/code", json!({ "code": "" })).await.0, 403);

    // A refused name or password leaves the setup open.
    let weak = json!({ "code": code, "name": "eva", "password": "password" });
    assert_eq!(new.post("setup", weak).await.0, 400);
    assert_eq!(new.set_up(&code, "Not a name").await.0, 400);
    assert_eq!(
        new.form().await,
        r#"{"named":false,"setup":true,"boxes":[]}"#
    );
}

#[tokio::test]
async fn the_setup_opens_again_with_a_new_code_when_the_last_admin_goes() {
    let new = New::start().await;
    let used = new.screen().unwrap();
    assert_eq!(new.set_up(&used, "eva").await.0, 200);
    let url = format!("{}/manage/api/admins/eva", new.edge.base());
    let gone = new.edge.client().delete(url).bearer_auth(key(&new.edge));
    assert_eq!(gone.send().await.unwrap().status(), 200);
    let code = new.screen().unwrap();
    assert_ne!(code, used);
    assert_eq!(new.post("setup/code", json!({ "code": used })).await.0, 403);
    assert_eq!(new.post("setup/code", json!({ "code": code })).await.0, 204);
}
