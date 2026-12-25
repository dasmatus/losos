//! A box switching from Authelia: its second factors carried over by
//! `losos-login import-authelia`, then used to sign in to LosOS Login. The
//! passkey signs in alone, by the handle Authelia gave its person, and
//! the app's codes are taken as the second step after a password.

use actix_web::dev::Service as _;
use actix_web::http::StatusCode;
use actix_web::test::{init_service, TestRequest};
use actix_web::{web, App};
use authelia::{AutheliaDb, AutheliaPasskey};
use authenticator::SoftKey;
use calls::{ask, authz_request, call};
use losos_ctl::people::People;
use losos_ctl::setup::validate_password;
use losos_ctl::signon::factor::seal::SealKey;
use losos_ctl::signon::factor::totp::Totp;
use losos_ctl::signon::http::{Asked, Route};
use losos_ctl::signon::import::files::ImportFiles;
use losos_ctl::signon::passkey::options::{Holder, Options};
use losos_ctl::signon::passkey::party::Party;
use losos_ctl::signon::passkey::register::{NewKey, Registration};
use losos_ctl::signon::passkey::wire::Credential;
use losos_ctl::signon::service::Service;
use losos_ctl::signon::sql::RqliteAt;
use losos_ctl::signon::store::Store;
use losos_ctl::signon::token::Token;
use serde_json::{json, Value};

#[path = "signon_common/authelia.rs"]
mod authelia;
#[path = "signon_common/authenticator.rs"]
mod authenticator;
#[path = "signon_common/calls.rs"]
mod calls;

/// A password drawn fresh on every run, so none is written in the source.
fn fresh_password() -> String {
    loop {
        let token = Token::fresh(&losos_ctl::ring_crypto::RingCrypto).expect("random");
        if validate_password(token.expose()).is_ok() {
            return token.expose().to_owned();
        }
    }
}

/// `key` registered as it was on Authelia, on `box.local`, with the
/// handle Authelia gave Eva there.
fn made_on_authelia(key: &mut SoftKey) -> NewKey {
    let party = Party::of("box.local").expect("a name");
    let holder = Holder::build()
        .handle(b"authelia-made-this-handle-for-eva")
        .name("eva")
        .display_name("Eva")
        .done();
    let options = Options::create(&party, &holder, b"made-on-authelia", &[]);
    let reply: Credential<_> =
        serde_json::from_value(key.create(&options, "https://box.local")).expect("shape");
    Registration::check(&party, &reply).expect("a good key")
}

fn files(dir: &tempfile::TempDir) -> ImportFiles {
    ImportFiles::build()
        .authelia_db(dir.path().join("db.sqlite3"))
        .authelia_key(dir.path().join("authelia-storage"))
        // Not asked: the test hands `run_into` a store.
        .rqlite(
            RqliteAt::build()
                .url(String::new())
                .password_file(dir.path().join("none"))
                .certificate(dir.path().join("none"))
                .done(),
        )
        .factor_key(dir.path().join("factor-key"))
        .report(dir.path().join("import.json"))
        .done()
}

#[actix_web::test]
async fn carried_factors_sign_in_and_a_second_run_changes_nothing() {
    let dir = tempfile::tempdir().expect("dir");
    let paths = files(&dir);
    let material = "9e8d7c6b5a493827161504f3e2d1c0b9a8978675645342312f1e0d0c0b0a0908";
    std::fs::write(paths.authelia_key(), format!("{material}\n")).expect("key");
    let db = AutheliaDb::make(paths.authelia_db(), 29, material);
    db.add_app("eva", ("SHA1", 6, 30), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
    let mut key = SoftKey::new();
    let made = made_on_authelia(&mut key);
    key.set_counter(41);
    db.add_passkey(
        &AutheliaPasskey::build()
            .rp_id("box.local")
            .name("eva")
            .label("Laptop")
            .id(made.id())
            .cose(made.cose())
            .sign_count(41)
            .handle(Some("authelia-made-this-handle-for-eva"))
            .legacy(false)
            .done(),
    );
    drop(db);
    let authelia_before = std::fs::read(paths.authelia_db()).expect("read");
    let store = Store::memory().expect("store");
    let now = Asked::now() - 120;
    let report = paths.run_into(&store, now).expect("import");
    assert_eq!(
        (report.apps().carried(), report.passkeys().carried()),
        (1, 1)
    );
    let written: Value =
        serde_json::from_slice(&std::fs::read(paths.report()).expect("report")).expect("json");
    assert_eq!(written["passkeys"]["carried"], 1);
    let again = paths.run_into(&store, now + 60).expect("again");
    assert_eq!((again.apps().carried(), again.apps().present()), (0, 1));
    assert_eq!(
        (again.passkeys().carried(), again.passkeys().present()),
        (0, 1)
    );
    assert_eq!(
        std::fs::read(paths.authelia_db()).expect("read"),
        authelia_before
    );

    let password = fresh_password();
    let secret = validate_password(&password).expect("a valid password");
    let people = People::new(dir.path().join("users.yml"), None);
    people
        .add("eva", "Eva Nová", "eva@example.org", &secret, &[])
        .expect("add");
    let service =
        Service::new(people, store).with_seal(SealKey::load(paths.factor_key()).expect("seal"));
    let app =
        init_service(App::new().configure(|c| Route::register(c, web::Data::new(service)))).await;

    let (_, options, _) = call(
        &app,
        ask(TestRequest::get().uri("/auth/api/firstfactor/passkey"), "").to_request(),
    )
    .await;
    let signed =
        json!({ "response": key.get(&options["data"], "https://box.local"), "targetURL": "/" });
    let (status, _, alone) = call(
        &app,
        ask(TestRequest::post().uri("/auth/api/firstfactor/passkey"), "")
            .set_json(&signed)
            .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "the carried passkey signs in alone");
    let answer = app
        .call(authz_request(&alone).to_request())
        .await
        .expect("answer");
    assert_eq!(answer.status(), StatusCode::OK);

    let first = json!({ "username": "eva", "password": password });
    let (_, _, cookie) = call(
        &app,
        ask(TestRequest::post().uri("/auth/api/firstfactor"), "")
            .set_json(&first)
            .to_request(),
    )
    .await;
    let original = Totp::from_bytes(b"12345678901234567890".to_vec());
    let code = json!({ "token": original.code_at(Totp::step_of(Asked::now())), "targetURL": "/" });
    let (status, _, _) = call(
        &app,
        ask(
            TestRequest::post().uri("/auth/api/secondfactor/totp"),
            &cookie,
        )
        .set_json(&code)
        .to_request(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "the carried app's code is taken");
}
