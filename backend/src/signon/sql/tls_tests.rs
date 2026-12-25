//! What stands between a program and rqlite: the password, and the
//! certificate checked before the password is sent.

use super::access::RqliteAt;
use super::mock::Mock;
use super::rqlite::RqliteClient;
use super::SqlDb;
use std::sync::atomic::Ordering;

#[test]
fn the_password_opens_it() {
    let mock = Mock::start();
    let client = RqliteClient::new(&mock.access).expect("client");
    assert!(client.readyz().expect("readyz"));
    // The second connection resumes the first one's session.
    assert!(client.readyz().expect("readyz again"));
    assert_eq!(mock.let_in.load(Ordering::Relaxed), 2);
}

#[test]
fn another_password_is_refused() {
    let mock = Mock::start();
    std::fs::write(&mock.access.password_file, "a-guess").expect("password");
    let db = SqlDb::open_rqlite(&mock.access).expect("client");
    let error = db.query("SELECT 1", &[]).expect_err("refused");
    assert!(error.to_string().contains("401"), "{error}");
    assert_eq!(mock.let_in.load(Ordering::Relaxed), 0);
}

#[test]
fn a_node_with_another_certificate_never_sees_the_password() {
    let mock = Mock::start();
    // A fresh certificate in the file, so the mock is now a stranger.
    let _ = Mock::certified(&mock.access);
    let client = RqliteClient::new(&mock.access).expect("client");
    let error = client.readyz().expect_err("refused");
    assert!(format!("{error:?}").contains("certificate"), "{error:?}");
    assert_eq!(mock.let_in.load(Ordering::Relaxed), 0);
}

#[test]
fn a_certificate_made_after_the_client_is_picked_up() {
    let mock = Mock::start();
    let right = std::fs::read(&mock.access.certificate).expect("cert.pem");
    std::fs::remove_file(&mock.access.certificate).expect("gone");
    let client = RqliteClient::new(&mock.access).expect("client");
    assert!(client.readyz().is_err());
    let _ = Mock::certified(&mock.access);
    assert!(client.readyz().is_err());
    std::fs::write(&mock.access.certificate, right).expect("back");
    assert!(client.readyz().expect("readyz"));
}

#[test]
fn plain_http_is_not_an_address() {
    let mock = Mock::start();
    let plain = RqliteAt {
        url: mock.access.url.replace("https://", "http://"),
        ..mock.access.clone()
    };
    assert!(SqlDb::open_rqlite(&plain).is_err());
}
