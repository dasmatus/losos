//! The gateway's named admins end to end: added with the manage key, signed
//! in with a password and an authenticator app, and turned out.

use serde_json::{json, Value};

use super::super::common::Edge;
use super::super::{get, key, start};
use super::phone::Phone;

/// An edge with one admin, eva, added with the manage key.
struct Office {
    edge: Edge,
    key: String,
}

impl Office {
    fn password() -> &'static str {
        "Correct-horse-42"
    }

    async fn start() -> Office {
        let edge = start(None, None).await;
        let key = key(&edge);
        let office = Office { edge, key };
        let eva = json!({ "name": "eva", "password": Self::password() });
        let (status, said) = office.post("/manage/api/admins", &office.key, eva).await;
        assert_eq!(status, 200, "{said}");
        assert_eq!(said["admins"][0]["addedBy"], "manage-key");
        office
    }

    async fn post(&self, path: &str, token: &str, body: Value) -> (u16, Value) {
        let url = format!("{}{path}", self.edge.base());
        let request = self.edge.client().post(url).bearer_auth(token).json(&body);
        let said = request.send().await.unwrap();
        let status = said.status().as_u16();
        (status, said.json().await.unwrap_or_default())
    }

    async fn delete(&self, path: &str, token: &str) -> u16 {
        let url = format!("{}{path}", self.edge.base());
        let request = self.edge.client().delete(url).bearer_auth(token);
        request.send().await.unwrap().status().as_u16()
    }

    async fn password_step(&self, password: &str) -> (u16, Value) {
        let body = json!({ "name": "eva", "password": password });
        self.post("/manage/api/sign-in", "", body).await
    }

    async fn code_step(&self, ticket: &Value, code: String) -> (u16, Value) {
        let body = json!({ "ticket": ticket, "code": code });
        self.post("/manage/api/sign-in/code", "", body).await
    }

    /// Eva's first sign-in: the code she used and her session.
    async fn first_sign_in(&self) -> (String, String) {
        let (status, asked) = self.password_step(Self::password()).await;
        assert_eq!(status, 200, "{asked}");
        let code = Phone::with(asked["app"]["secret"].as_str().unwrap()).code();
        let (status, said) = self.code_step(&asked["ticket"], code.clone()).await;
        assert_eq!(status, 200, "{said}");
        assert_eq!(said["name"], "eva");
        (code, said["token"].as_str().unwrap().to_string())
    }

    async fn opens(&self, token: &str) -> u16 {
        get(&self.edge, "/manage/api/boxes", Some(token)).await.0
    }
}

#[tokio::test]
async fn an_admin_signs_in_with_a_password_and_a_code() {
    let office = Office::start().await;
    let (_, form) = get(&office.edge, "/manage/api/sign-in", None).await;
    assert_eq!(form, r#"{"named":true,"setup":false,"boxes":[]}"#);

    let (status, said) = office.password_step("Wrong-horse-42").await;
    assert_eq!((status, &said["ticket"]), (403, &Value::Null));

    let (used, session) = office.first_sign_in().await;
    assert_eq!(office.opens(&session).await, 200);
    let (_, list) = get(&office.edge, "/manage/api/admins", Some(&session)).await;
    let list: Value = serde_json::from_str(&list).unwrap();
    assert_eq!(list["you"], "eva");
    assert_eq!(list["admins"][0]["secondFactor"], true);

    // From now on the password alone gives no secret and no session, and the
    // code that was used is refused.
    let (_, asked) = office.password_step(Office::password()).await;
    assert_eq!(asked["app"], Value::Null);
    assert_eq!(office.opens(asked["ticket"].as_str().unwrap()).await, 401);
    let (status, _) = office.code_step(&asked["ticket"], used).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn signing_out_a_new_password_and_a_removal_end_the_session() {
    let office = Office::start().await;
    let (_, session) = office.first_sign_in().await;
    assert_eq!(office.delete("/manage/api/session", &session).await, 204);
    assert_eq!(office.opens(&session).await, 401);

    let new = json!({ "password": "Another-horse-43", "forgetApp": true });
    let path = "/manage/api/admins/eva/password";
    assert_eq!(office.post(path, &office.key, new).await.0, 200);
    assert_eq!(office.password_step(Office::password()).await.0, 403);
    let (_, asked) = office.password_step("Another-horse-43").await;
    let phone = Phone::with(asked["app"]["secret"].as_str().unwrap());
    let (_, said) = office.code_step(&asked["ticket"], phone.code()).await;
    let session = said["token"].as_str().unwrap().to_string();
    assert_eq!(office.opens(&session).await, 200);

    let gone = office.delete("/manage/api/admins/eva", &office.key).await;
    assert_eq!(gone, 200);
    assert_eq!(office.opens(&session).await, 401);
    assert_eq!(office.opens(&office.key).await, 200);
}

#[tokio::test]
async fn nobody_changes_the_admins_without_signing_in() {
    let office = Office::start().await;
    let adam = json!({ "name": "adam", "password": Office::password() });
    let (status, _) = office.post("/manage/api/admins", "", adam.clone()).await;
    assert_eq!(status, 401);
    assert_eq!(office.delete("/manage/api/admins/eva", "").await, 401);
    let weak = json!({ "name": "adam", "password": "password" });
    let (status, said) = office.post("/manage/api/admins", &office.key, weak).await;
    assert_eq!(status, 400);
    assert!(said["error"].as_str().unwrap().starts_with("password must"));

    let (_, session) = office.first_sign_in().await;
    let (status, said) = office.post("/manage/api/admins", &session, adam).await;
    assert_eq!(status, 200, "{said}");
    assert_eq!(said["admins"][0]["addedBy"], "eva");
}
