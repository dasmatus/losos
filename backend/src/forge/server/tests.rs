use super::*;
use actix_web::test::TestRequest;

#[test]
fn the_admin_token_file_must_hold_a_token_shaped_secret() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("admin-token");
    // A token the box made goes on working.
    let made = super::super::db::new_token().unwrap();
    std::fs::write(&p, format!("{made}\n")).unwrap();
    assert_eq!(ensure_admin_token(&p).unwrap(), made);
    // A file that is not a token (a config dump, a note) is replaced.
    for junk in ["", "a short one", "line one\nline two\nanother line"] {
        std::fs::write(&p, junk).unwrap();
        let t = ensure_admin_token(&p).unwrap();
        assert_eq!(t.len(), 40);
        assert!(t.bytes().all(|b| b.is_ascii_alphanumeric()));
        assert_eq!(ensure_admin_token(&p).unwrap(), t, "kept after the remake");
    }
}

#[test]
fn a_sender_is_read_from_its_headers() {
    let post = || TestRequest::post().insert_header(("host", "box.local"));
    let sent = |request: TestRequest| cross_site(&request.to_http_request());
    assert!(sent(post().insert_header(("sec-fetch-site", "cross-site"))));
    assert!(sent(
        post().insert_header(("origin", "https://evil.example"))
    ));
    assert!(!sent(post().insert_header(("origin", "https://box.local"))));
    assert!(!sent(post()), "git sends neither");
    let get = TestRequest::get().insert_header(("sec-fetch-site", "cross-site"));
    assert!(!sent(get), "a GET changes nothing");
}
