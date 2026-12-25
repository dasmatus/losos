use std::path::Path;

use serde_json::json;

use super::*;

fn syncing(at: &Path, url: &str) -> Syncing {
    Syncing {
        url: url.to_string(),
        folder: Folder::within(&at.join("records"), url, None, &at.join("LosOS")).unwrap(),
        keychain: Arc::new(crate::keychain::own::PrivateFiles::new(at)),
    }
}

#[test]
fn the_windows_session_makes_one_password_and_it_is_kept() {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.server_addr().to_ip().unwrap());
    let box_side = std::thread::spawn(move || {
        let mut request = server.recv().unwrap();
        let mut body = String::new();
        request.as_reader().read_to_string(&mut body).unwrap();
        let cookie = request.headers().iter().find(|h| h.field.equiv("Cookie"));
        let seen = format!("{} {} {body}", request.url(), cookie.unwrap().value);
        let cloud = json!({ "user": "eva", "appPassword": "one-two", "path": "/x" });
        let made = json!({ "data": { "deviceBackups": { "cloud": cloud, "repos": null } } });
        request
            .respond(tiny_http::Response::from_string(made.to_string()))
            .unwrap();
        seen
    });
    let dir = tempfile::tempdir().unwrap();
    let syncing = syncing(dir.path(), &url);
    assert_eq!(syncing.kept().unwrap(), None);
    assert!(!syncing.folder.wanted());
    let window = Window {
        url: &url,
        pin: None,
        session: "s1",
    };
    syncing.ask(&window, "Eva’s phone").unwrap();
    let seen = box_side.join().unwrap();
    assert!(seen.starts_with("/api/graphql losos_session=s1 "), "{seen}");
    assert!(seen.contains(r#""only":"cloud""#), "{seen}");
    let kept = syncing.kept().unwrap().unwrap();
    assert_eq!(
        (&**kept.credential.user(), &**kept.credential.secret()),
        ("eva", "one-two")
    );
    assert!(syncing.folder.wanted());
}

#[test]
fn nothing_is_synced_without_a_password() {
    let dir = tempfile::tempdir().unwrap();
    let syncing = syncing(dir.path(), "http://127.0.0.1:9");
    let refused = syncing.watch(|| true, |_| {}).unwrap_err();
    assert_eq!(refused.code(), "losos::sync::password");
    assert!(!dir.path().join("LosOS").exists());
}
