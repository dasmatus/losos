//! Signing in through a box (`server::manage::through_box`): an admin links
//! their account on the box, and its approval signs them in from then on. The
//! test signs as the box does.

use losos_registrar::opts::ManageOpts;
use losos_registrar::sign_in::SignInOpts;
use losos_sign_in_core::approval::Approval;
use losos_sign_in_core::token::Token;
use serde_json::{json, Value};

use super::super::common::{Edge, TenantSpec};
use super::super::{get, TOKEN};
use super::phone::Phone;

/// An edge with the admin "eva" signed in, and a box that joined it.
struct Joined {
    edge: Edge,
    session: String,
}

impl Joined {
    async fn start() -> Self {
        let tenant = TenantSpec::new("office-box", "office-box.example.test", TOKEN);
        let edge = Edge::start_custom("through-box", &[tenant], |opts, dir| {
            opts.set_sign_in(Some(SignInOpts::new("all")));
            opts.set_manage(Some(ManageOpts::keyed(dir.path_str("manage-key"))));
        })
        .await;
        let mut joined = Self {
            edge,
            session: String::new(),
        };
        joined.session = joined.first_admin().await;
        let said = joined
            .edge
            .register("office-box", "office-box.example.test", TOKEN)
            .await;
        assert_eq!(said.0, 200);
        joined.beat(true).await;
        joined
    }

    async fn first_admin(&self) -> String {
        let code = std::fs::read_to_string(self.edge.dir().join("setup-code")).unwrap();
        let eva = json!({ "code": code.trim(), "name": "eva", "password": "Correct-horse-42" });
        let (_, begun) = self.post("setup", eva).await;
        let phone = Phone::with(begun["app"]["secret"].as_str().unwrap());
        let typed = json!({ "ticket": begun["ticket"], "code": phone.code() });
        let (_, said) = self.post("sign-in/code", typed).await;
        said["token"].as_str().unwrap().to_string()
    }

    async fn beat(&self, managed: bool) {
        let body = json!({
            "appliance_id": "office-box",
            "token": TOKEN,
            "managed": managed,
            "sign_in": { "lan": "office", "people": [] },
        });
        assert_eq!(self.edge.post("/heartbeat", body).await.0, 200);
    }

    async fn post(&self, path: &str, body: Value) -> (u16, Value) {
        let url = format!("{}/manage/api/{path}", self.edge.base());
        let asked = self.edge.client().post(url).bearer_auth(&self.session);
        let said = asked.json(&body).send().await.unwrap();
        (
            said.status().as_u16(),
            said.json().await.unwrap_or_default(),
        )
    }

    /// The ask that `path` sends to the box.
    async fn ask(&self, path: &str) -> Token {
        let (status, said) = self.post(path, json!({ "id": "office-box" })).await;
        assert_eq!(status, 200, "{said}");
        let url = said["url"].as_str().unwrap();
        let ask = url.strip_prefix("https://office.local/gateway#").unwrap();
        Token::parse(ask).unwrap()
    }

    /// What the box of `secret` answers to `ask` for `account`.
    async fn answer(&self, ask: &Token, account: &str, secret: &str) -> (u16, Value) {
        let approval = Approval::sign(secret, ask, account).unwrap();
        let said = json!({ "ask": ask.expose(), "account": account, "approval": approval });
        self.post("sign-in/box/approval", said).await
    }

    async fn form(&self) -> Value {
        let said = get(&self.edge, "/manage/api/sign-in", None).await.1;
        serde_json::from_str(&said).unwrap()
    }
}

#[tokio::test]
async fn a_linked_account_signs_its_admin_in() {
    let joined = Joined::start().await;
    assert_eq!(joined.form().await["boxes"], json!([]));
    let unlinked = json!({ "id": "office-box" });
    assert_eq!(joined.post("sign-in/box", unlinked).await.0, 404);

    let ask = joined.ask("me/box").await;
    let linked = joined.answer(&ask, "anna", TOKEN).await;
    assert_eq!(linked, (200, json!({ "linked": "office" })));
    let boxes = json!([{ "id": "office-box", "name": "office" }]);
    assert_eq!(joined.form().await["boxes"], boxes);

    let ask = joined.ask("sign-in/box").await;
    let (status, said) = joined.answer(&ask, "anna", TOKEN).await;
    assert_eq!((status, &said["name"]), (200, &json!("eva")), "{said}");
    let session = said["token"].as_str();
    let admins = get(&joined.edge, "/manage/api/admins", session).await;
    assert_eq!(admins.0, 200);
    assert!(admins.1.contains(r#""box":"office-box""#), "{}", admins.1);

    // An answer counts once, and for the linked account only.
    assert_eq!(joined.answer(&ask, "anna", TOKEN).await.0, 403);
    let ask = joined.ask("sign-in/box").await;
    assert_eq!(joined.answer(&ask, "bob", TOKEN).await.0, 403);

    let url = format!("{}/manage/api/me/box", joined.edge.base());
    let gone = joined
        .edge
        .client()
        .delete(url)
        .bearer_auth(&joined.session);
    assert_eq!(gone.send().await.unwrap().status(), 200);
    assert_eq!(joined.form().await["boxes"], json!([]));
}

#[tokio::test]
async fn nobody_but_the_box_and_its_admin_can_link() {
    let mut joined = Joined::start().await;
    let ask = joined.ask("me/box").await;
    let other = "another-box-token-0123456789abcdef0123456";
    assert_eq!(joined.answer(&ask, "anna", other).await.0, 403);

    // Someone else brings the right answer back.
    let ask = joined.ask("me/box").await;
    let session = std::mem::replace(&mut joined.session, "0".repeat(64));
    assert_eq!(joined.answer(&ask, "anna", TOKEN).await.0, 401);
    joined.session = session;
    assert_eq!(joined.form().await["boxes"], json!([]));

    // A box that left the gateway vouches for nobody.
    joined.beat(false).await;
    let left = json!({ "id": "office-box" });
    assert_eq!(joined.post("me/box", left).await.0, 409);
}
