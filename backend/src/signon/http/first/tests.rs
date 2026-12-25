//! `user/info` names the second steps a person has while their session
//! still waits at one: the sign-in without JavaScript picks its form by it.

use super::super::Route;
use super::Service;
use crate::people::People;
use crate::ring_crypto::RingCrypto;
use crate::setup::Secret;
use crate::signon::factor::rows::PasskeyRow;
use crate::signon::store::Store;
use crate::signon::token::Token;
use actix_web::test::{call_and_read_body_json, init_service, TestRequest};
use actix_web::{web, App};
use serde_json::{json, Value};

/// What `user/info` says of Eva right after her password, with an app, a
/// passkey, both or neither kept for her.
async fn info(app: bool, passkey: bool) -> Value {
    let dir = tempfile::tempdir().expect("dir");
    let people = People::new(dir.path().join("users.yml"), None);
    let password = Token::fresh(&RingCrypto).expect("random");
    people
        .add("eva", "Eva", "", &Secret::new(password.expose()), &[])
        .expect("add");
    let service = Service::new(people, Store::memory().expect("store"));
    service
        .store()
        .rows(|rows| {
            if app {
                rows.put_app("eva", b"sealed", 1, 1)?;
            }
            if passkey {
                rows.add_passkey(
                    &PasskeyRow::build()
                        .id(b"id".to_vec())
                        .name("eva".to_owned())
                        .label("Key".to_owned())
                        .cose(Vec::new())
                        .sign_count(0)
                        .created(1)
                        .used(None)
                        .done(),
                )?;
            }
            Ok(())
        })
        .expect("factors");
    let now = super::Asked::now();
    let token = service
        .sign_in("eva", password.expose(), "192.0.2.7", false, now)
        .expect("signed in");
    let server =
        init_service(App::new().configure(|c| Route::register(c, web::Data::new(service)))).await;
    let ask = TestRequest::get()
        .uri("/auth/api/user/info")
        .insert_header(("host", "box.local"))
        .insert_header(("cookie", format!("losos_session={}", token.expose())));
    let answer: Value = call_and_read_body_json(&server, ask.to_request()).await;
    json!([answer["data"]["has_totp"], answer["data"]["has_webauthn"]])
}

#[actix_web::test]
async fn an_authenticator_app_is_named() {
    assert_eq!(info(true, false).await, json!([true, false]));
}

#[actix_web::test]
async fn a_passkey_is_named() {
    assert_eq!(info(false, true).await, json!([false, true]));
}

#[actix_web::test]
async fn both_are_named() {
    assert_eq!(info(true, true).await, json!([true, true]));
}

#[actix_web::test]
async fn neither_is_named_for_a_person_without_one() {
    assert_eq!(info(false, false).await, json!([false, false]));
}
