use axum::http::{header, HeaderMap, StatusCode};
use base64::Engine as _;

use super::Asked;
use crate::machines::Place;
use crate::market::{Door, Watched};
use crate::storage::Berth;

#[test]
fn only_restic_paths_pass() {
    for path in [
        "",
        "config",
        "keys/",
        "keys/0123abcd",
        "data/",
        "data/ab/ab12cd",
        "data/ab12cd",
        "locks/ff00",
        "snapshots/",
        "index/00",
    ] {
        assert!(Asked::is_repo_path(path), "{path}");
    }
    for path in [
        "../etc/passwd",
        "data/../config",
        "data/a/ab12",
        "data/zz/ab12",
        "keys/not-hex",
        "admin",
        "config/x",
        "data/ab/cd/ef",
    ] {
        assert!(!Asked::is_repo_path(path), "{path}");
    }
}

#[test]
fn a_door_key_is_the_secrets_sha256() {
    let key = Asked::key_of("abc");
    assert_eq!(
        key,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert!(Door::is_key(&key));
    assert!(!Door::is_key(&key.to_uppercase()) && !Door::is_key("ab") && !Door::is_key(""));
}

#[test]
fn order_ids_are_the_markets_shape() {
    assert!(Asked::is_order("ord_ab12"));
    for id in ["ord_", "ord_AB12", "lst_ab12", "ord_ab/../x"] {
        assert!(!Asked::is_order(id), "{id}");
    }
}

#[test]
fn a_secret_counts_only_for_the_order_it_names() {
    let mut headers = HeaderMap::new();
    let mut sign = |scheme: &str, text: &str| {
        let text = base64::engine::general_purpose::STANDARD.encode(text);
        let value = format!("{scheme} {text}").parse().expect("a header");
        headers.insert(header::AUTHORIZATION, value);
        Asked::secret(&headers, "ord_ab12")
    };
    // A secret may have a colon in it; an order may not.
    assert_eq!(sign("Basic", "ord_ab12:to:ken").as_deref(), Some("to:ken"));
    assert_eq!(sign("Basic", "ord_cd34:token"), None);
    assert_eq!(sign("Basic", "ord_ab12:"), None);
    assert_eq!(sign("Bearer", "ord_ab12:token"), None);
}

#[test]
fn a_head_answer_keeps_the_size_of_the_file() {
    let from = HeaderMap::from_iter([
        (header::CONTENT_LENGTH, "155".parse().expect("a length")),
        (header::CONTENT_TYPE, "text/plain".parse().expect("a type")),
        (header::SERVER, "rest-server".parse().expect("a name")),
    ]);
    let head = Asked::answer_headers(true, &from);
    assert_eq!(head[header::CONTENT_LENGTH], "155");
    assert!(!head.contains_key(header::SERVER));
    // A body answer gets its length from the body the door sends.
    let get = Asked::answer_headers(false, &from);
    assert!(!get.contains_key(header::CONTENT_LENGTH));
    assert_eq!(get[header::CONTENT_TYPE], "text/plain");
}

#[tokio::test]
async fn only_a_server_that_takes_the_password_answers() {
    let app = axum::Router::new().fallback(|headers: HeaderMap| async move {
        let sent = headers.get(header::AUTHORIZATION).cloned();
        let wanted = base64::engine::general_purpose::STANDARD.encode("edge:right");
        if sent.is_some_and(|sent| sent == format!("Basic {wanted}").as_str()) {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::UNAUTHORIZED
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await;
    let listener = listener.expect("a port");
    let edge_port = listener.local_addr().expect("local_addr").port();
    tokio::spawn(async move { axum::serve(listener, app).await });
    let watched = ["right", "wrong"].map(|password| watched(password, edge_port));
    let door = super::Door::new().expect("a client");
    let answers = door.ask_all(&watched).await;
    assert_eq!(answers.by_order().get("right"), Some(&true));
    assert_eq!(answers.by_order().get("wrong"), Some(&false));
    assert!(!answers.shut(), "both were reached");
}

fn watched(password: &str, edge_port: u16) -> Watched {
    Watched::build()
        .order_id(password.to_string())
        .berth(Berth::new(Place::new(0, edge_port)))
        .password(password.to_string())
        .answered(true)
        .done()
}

/// A port that answers every request with `status` and `headers`.
async fn stand_in(status: StatusCode, headers: HeaderMap) -> u16 {
    let app = axum::Router::new().fallback(move || async move { (status, headers) });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await;
    let listener = listener.expect("a port");
    let port = listener.local_addr().expect("local_addr").port();
    tokio::spawn(async move { axum::serve(listener, app).await });
    port
}

#[tokio::test]
async fn a_server_that_cannot_read_its_disk_or_points_elsewhere_does_not_answer() {
    let well = stand_in(StatusCode::OK, HeaderMap::new()).await;
    let to = format!("http://127.0.0.1:{well}/")
        .parse()
        .expect("a header");
    let away = HeaderMap::from_iter([(header::LOCATION, to)]);
    let ports = [
        ("well", well),
        (
            "broken",
            stand_in(StatusCode::INTERNAL_SERVER_ERROR, HeaderMap::new()).await,
        ),
        ("away", stand_in(StatusCode::FOUND, away).await),
    ];
    let watched = ports.map(|(name, port)| watched(name, port));
    let door = super::Door::new().expect("a client");
    let answers = door.ask_all(&watched).await;
    let up = ["well", "broken", "away"].map(|name| answers.by_order()[name]);
    assert_eq!(up, [true, false, false]);
}
