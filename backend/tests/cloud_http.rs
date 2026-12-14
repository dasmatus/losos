//! LosOS Cloud over HTTP: the routes the Nextcloud apps, file managers and
//! the web app use, against the real server on a temporary folder.

use actix_web::http::StatusCode;
use actix_web::test::{call_service, init_service, read_body, TestRequest};
use actix_web::{App, HttpResponse};
use base64::Engine;
use losos_ctl::cloud::{server, Cloud, Config};
use std::sync::Arc;

macro_rules! app {
    ($cloud:expr) => {
        init_service(App::new().configure(server::configure($cloud.clone(), true))).await
    };
}

fn cloud() -> (tempfile::TempDir, Arc<Cloud>) {
    let d = tempfile::tempdir().unwrap();
    let c = Arc::new(Cloud::open(d.path(), Config::default()).unwrap());
    (d, c)
}

fn as_alice(r: TestRequest) -> TestRequest {
    r.insert_header(("x-losos-cloud-user", "alice"))
        .insert_header(("x-losos-cloud-name", "Alice Example"))
        .insert_header(("host", "box.local"))
}

fn method(m: &str, path: &str) -> TestRequest {
    TestRequest::default()
        .method(actix_web::http::Method::from_bytes(m.as_bytes()).unwrap())
        .uri(path)
}

fn h(r: &actix_web::dev::ServiceResponse, name: &str) -> String {
    r.headers()
        .get(name)
        .unwrap_or_else(|| panic!("no {name} header"))
        .to_str()
        .unwrap()
        .to_owned()
}

async fn text(resp: actix_web::dev::ServiceResponse) -> String {
    String::from_utf8(read_body(resp).await.to_vec()).unwrap()
}

fn basic(u: &str, p: &str) -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{u}:{p}"))
    )
}

const PROPS: &str = r#"<?xml version="1.0"?>
<d:propfind xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns" xmlns:nc="http://nextcloud.org/ns">
 <d:prop><d:getetag/><d:resourcetype/><d:getcontentlength/><oc:fileid/><oc:id/><oc:permissions/><oc:size/><oc:checksums/><nc:has-preview/><oc:favorite/><x:nope xmlns:x="urn:x"/></d:prop>
</d:propfind>"#;

#[actix_web::test]
async fn status_and_capabilities_answer_without_sign_in() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(&app, TestRequest::get().uri("/status.php").to_request()).await;
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["installed"], true);
    assert_eq!(v["productname"], "LosOS Cloud");
    let r = call_service(
        &app,
        TestRequest::get()
            .uri("/ocs/v1.php/cloud/capabilities?format=json")
            .to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["ocs"]["meta"]["statuscode"], 100);
    assert_eq!(v["ocs"]["data"]["capabilities"]["dav"]["chunking"], "1.0");
    let r = call_service(
        &app,
        TestRequest::get()
            .uri("/ocs/v2.php/cloud/capabilities")
            .to_request(),
    )
    .await;
    let body = text(r).await;
    assert!(body.contains("<statuscode>200</statuscode>"), "{body}");
}

#[actix_web::test]
async fn webdav_needs_a_person() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(&app, method("PROPFIND", "/remote.php/webdav/").to_request()).await;
    assert_eq!(r.status(), 401);
    assert!(r.headers().contains_key("www-authenticate"));
    let r = call_service(
        &app,
        method("PROPFIND", "/remote.php/webdav/")
            .insert_header(("authorization", basic("alice", "wrong")))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 401);
}

#[actix_web::test]
async fn put_propfind_get_and_the_root_etag() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(
        &app,
        as_alice(method("PROPFIND", "/remote.php/dav/files/alice/"))
            .insert_header(("depth", "0"))
            .set_payload(PROPS)
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::MULTI_STATUS);
    let before = text(r).await;
    assert!(
        before.contains("<oc:permissions>RGCK</oc:permissions>"),
        "{before}"
    );

    let r = call_service(
        &app,
        as_alice(method("MKCOL", "/remote.php/dav/files/alice/Docs")).to_request(),
    )
    .await;
    assert_eq!(r.status(), 201);
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/dav/files/alice/Docs/a%20b.txt"))
            .insert_header(("x-oc-mtime", "1700000000"))
            .insert_header((
                "oc-checksum",
                "SHA1:a9993e364706816aba3e25717850c26c9cd0d89d",
            ))
            .set_payload("abc")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 201);
    assert_eq!(h(&r, "x-oc-mtime"), "accepted");
    let etag = h(&r, "oc-etag");
    let fileid = h(&r, "oc-fileid");
    assert!(fileid.ends_with(c.store.instance()));

    let r = call_service(
        &app,
        as_alice(method("PROPFIND", "/remote.php/dav/files/alice/"))
            .insert_header(("depth", "infinity"))
            .set_payload(PROPS)
            .to_request(),
    )
    .await;
    let after = text(r).await;
    assert!(
        after.contains("<d:href>/remote.php/dav/files/alice/Docs/a%20b.txt</d:href>"),
        "{after}"
    );
    assert!(after.contains(&format!(
        "<d:getetag>{}</d:getetag>",
        etag.replace('"', "&quot;")
    )));
    assert!(after.contains("<oc:checksums><oc:checksum>SHA1:a9993e364706816aba3e25717850c26c9cd0d89d</oc:checksum></oc:checksums>"));
    assert!(after.contains("<oc:permissions>RGDNVW</oc:permissions>"));
    assert!(
        after.contains(r#"<x:nope xmlns:x="urn:x"/>"#),
        "unknown props are 404s"
    );
    let root_etag = |s: &str| {
        s.split("<d:getetag>")
            .nth(1)
            .unwrap()
            .split("</d:getetag>")
            .next()
            .unwrap()
            .to_owned()
    };
    assert_ne!(
        root_etag(&before),
        root_etag(&after),
        "the root's ETag moved"
    );

    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/remote.php/webdav/Docs/a%20b.txt")).to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    assert_eq!(h(&r, "etag"), etag);
    assert!(h(&r, "content-security-policy").contains("sandbox"));
    assert_eq!(text(r).await, "abc");

    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/remote.php/webdav/Docs/a%20b.txt"))
            .insert_header(("if-none-match", etag.as_str()))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 304);

    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/remote.php/webdav/Docs/a%20b.txt"))
            .insert_header(("range", "bytes=1-"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 206);
    assert_eq!(text(r).await, "bc");
}

#[actix_web::test]
async fn a_bad_checksum_or_a_short_body_is_refused() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/x.txt"))
            .insert_header((
                "oc-checksum",
                "SHA1:0000000000000000000000000000000000000000",
            ))
            .set_payload("abc")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 400);
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/x.txt"))
            .insert_header(("oc-total-length", "10"))
            .set_payload("abc")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 400);
    assert!(c.store.stat("alice", "x.txt").is_err());
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/missing/x.txt"))
            .set_payload("abc")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 409);
}

/// The body of a request in many small pieces, as from the network, and
/// optionally breaking off after them.
fn pieces(body: &[u8], piece: usize, cut: bool) -> actix_web::dev::Payload {
    let mut parts: Vec<Result<actix_web::web::Bytes, actix_web::error::PayloadError>> = body
        .chunks(piece)
        .map(|c| Ok(actix_web::web::Bytes::copy_from_slice(c)))
        .collect();
    if cut {
        parts.push(Err(actix_web::error::PayloadError::Incomplete(None)));
    }
    let stream: std::pin::Pin<
        Box<
            dyn futures_util::Stream<
                Item = Result<actix_web::web::Bytes, actix_web::error::PayloadError>,
            >,
        >,
    > = Box::pin(futures_util::stream::iter(parts));
    stream.into()
}

#[actix_web::test]
async fn a_body_of_many_batches_lands_whole() {
    let (d, c) = cloud();
    let app = app!(c);
    // Two and a half batches and a few bytes, in pieces that never line up
    // with a batch.
    let len = losos_ctl::cloud::dav::BATCH * 5 / 2 + 13;
    let body: Vec<u8> = (0..len).map(|i| (i * 31 % 251) as u8).collect();
    let sum = {
        let mut sha = ring::digest::Context::new(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY);
        sha.update(&body);
        sha.finish()
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/big.bin"))
            .insert_header(("oc-checksum", format!("SHA1:{sum}")))
            .insert_header(("oc-total-length", len.to_string()))
            .to_request()
            .replace_payload(pieces(&body, 7_919, false))
            .0,
    )
    .await;
    assert_eq!(r.status(), 201);
    assert_eq!(c.store.read_bytes("alice", "big.bin").unwrap(), body);
    assert_eq!(
        c.store
            .stat("alice", "big.bin")
            .unwrap()
            .checksum
            .as_deref(),
        Some(format!("SHA1:{sum}").as_str())
    );

    // Cut off after a batch went to disk: refused, and nothing left behind.
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/cut.bin"))
            .to_request()
            .replace_payload(pieces(
                &body[..losos_ctl::cloud::dav::BATCH + 100],
                65_536,
                true,
            ))
            .0,
    )
    .await;
    assert_eq!(r.status(), 400);
    assert!(c.store.stat("alice", "cut.bin").is_err());
    let uploads = d.path().join("alice/uploads");
    for _ in 0..50 {
        if std::fs::read_dir(&uploads).unwrap().next().is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(std::fs::read_dir(&uploads).unwrap().count(), 0);
}

#[actix_web::test]
async fn if_match_protects_a_concurrent_edit() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/f.txt"))
            .set_payload("one")
            .to_request(),
    )
    .await;
    let etag = h(&r, "etag");
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/f.txt"))
            .insert_header(("if-match", "\"stale\""))
            .set_payload("two")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 412);
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/f.txt"))
            .insert_header(("if-match", etag.as_str()))
            .set_payload("two")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 204);
}

#[actix_web::test]
async fn move_copy_delete_and_the_trash_bin() {
    let (_d, c) = cloud();
    let app = app!(c);
    for (m, p) in [
        ("MKCOL", "/remote.php/webdav/A"),
        ("MKCOL", "/remote.php/webdav/B"),
    ] {
        assert_eq!(
            call_service(&app, as_alice(method(m, p)).to_request())
                .await
                .status(),
            201
        );
    }
    call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/A/f.txt"))
            .set_payload("x")
            .to_request(),
    )
    .await;
    let id = c.store.stat("alice", "A/f.txt").unwrap().id;
    let r = call_service(
        &app,
        as_alice(method("MOVE", "/remote.php/webdav/A/f.txt"))
            .insert_header(("destination", "https://box.local/remote.php/webdav/B/g.txt"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 201);
    assert_eq!(c.store.stat("alice", "B/g.txt").unwrap().id, id);

    let r = call_service(
        &app,
        as_alice(method("COPY", "/remote.php/webdav/B/g.txt"))
            .insert_header(("destination", "/remote.php/webdav/A/f.txt"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 201);
    let r = call_service(
        &app,
        as_alice(method("MOVE", "/remote.php/webdav/B/g.txt"))
            .insert_header(("destination", "/remote.php/webdav/A/f.txt"))
            .insert_header(("overwrite", "F"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 412);
    let r = call_service(
        &app,
        as_alice(method("MOVE", "/remote.php/webdav/B/g.txt"))
            .insert_header(("destination", "/remote.php/dav/files/bob/x"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 403, "never into another person's files");

    let r = call_service(
        &app,
        as_alice(method("DELETE", "/remote.php/webdav/A")).to_request(),
    )
    .await;
    assert_eq!(r.status(), 204);
    let r = call_service(
        &app,
        as_alice(method("PROPFIND", "/remote.php/dav/trashbin/alice/trash"))
            .insert_header(("depth", "1"))
            .to_request(),
    )
    .await;
    let body = text(r).await;
    assert!(
        body.contains("<nc:trashbin-original-location>A</nc:trashbin-original-location>"),
        "{body}"
    );
    let stored = c.store.trash("alice").unwrap()[0].stored.clone();
    let r = call_service(
        &app,
        as_alice(method(
            "MOVE",
            &format!(
                "/remote.php/dav/trashbin/alice/trash/{}",
                losos_ctl::cloud::util::encode_path(&stored)
            ),
        ))
        .insert_header((
            "destination",
            format!("/remote.php/dav/trashbin/alice/restore/{stored}"),
        ))
        .to_request(),
    )
    .await;
    assert_eq!(r.status(), 201);
    assert!(c.store.stat("alice", "A/f.txt").is_ok());
}

#[actix_web::test]
async fn chunked_upload_v2_joins_in_order() {
    let (_d, c) = cloud();
    let app = app!(c);
    let dest = "https://box.local/remote.php/dav/files/alice/big.bin";
    let r = call_service(
        &app,
        as_alice(method("MKCOL", "/remote.php/dav/uploads/alice/t123"))
            .insert_header(("destination", dest))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 201);
    for (n, part) in [("2", "world"), ("1", "hello "), ("10", "!")] {
        let r = call_service(
            &app,
            as_alice(method(
                "PUT",
                &format!("/remote.php/dav/uploads/alice/t123/{n}"),
            ))
            .insert_header(("destination", dest))
            .insert_header(("oc-total-length", "12"))
            .set_payload(part)
            .to_request(),
        )
        .await;
        assert_eq!(r.status(), 201);
    }
    let r = call_service(
        &app,
        as_alice(method("PROPFIND", "/remote.php/dav/uploads/alice/t123"))
            .insert_header(("depth", "1"))
            .to_request(),
    )
    .await;
    assert!(text(r)
        .await
        .contains("/remote.php/dav/uploads/alice/t123/10"));
    let r = call_service(
        &app,
        as_alice(method("MOVE", "/remote.php/dav/uploads/alice/t123/.file"))
            .insert_header(("destination", dest))
            .insert_header(("oc-total-length", "12"))
            .insert_header(("x-oc-mtime", "1600000000"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 201, "{:?}", r.headers());
    assert!(r.headers().contains_key("oc-fileid"));
    assert_eq!(
        c.store.read_bytes("alice", "big.bin").unwrap(),
        b"hello world!"
    );
    assert_eq!(c.store.stat("alice", "big.bin").unwrap().mtime, 1600000000);
}

#[actix_web::test]
async fn login_flow_v2_end_to_end() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(
        &app,
        TestRequest::post()
            .uri("/index.php/login/v2")
            .insert_header(("host", "box.local"))
            .insert_header(("x-forwarded-proto", "https"))
            .insert_header((
                "user-agent",
                "Mozilla/5.0 (Linux) mirall/3.16.0 (Nextcloud)",
            ))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    let login_url = v["login"].as_str().unwrap().to_owned();
    let poll = v["poll"]["token"].as_str().unwrap().to_owned();
    assert_eq!(
        v["poll"]["endpoint"],
        "https://box.local/index.php/login/v2/poll"
    );
    let token = login_url.rsplit('/').next().unwrap().to_owned();

    let poll_req = || {
        TestRequest::post()
            .uri("/index.php/login/v2/poll")
            .insert_header(("host", "box.local"))
            .insert_header(("content-type", "application/x-www-form-urlencoded"))
            .set_payload(format!("token={poll}"))
            .to_request()
    };
    assert_eq!(call_service(&app, poll_req()).await.status(), 404);

    let r = call_service(
        &app,
        TestRequest::get()
            .uri(login_url.trim_start_matches("https://box.local"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 302);
    assert_eq!(h(&r, "location"), format!("/cloud/connect/{token}"));

    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri(&format!("/cloud/api/connect/{token}"))).to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["client"], "Nextcloud desktop on Linux");
    let r = call_service(
        &app,
        as_alice(TestRequest::post().uri(&format!("/cloud/api/connect/{token}")))
            .insert_header(("origin", "https://evil.example"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 403, "another site cannot grant it");
    let r = call_service(
        &app,
        as_alice(TestRequest::post().uri(&format!("/cloud/api/connect/{token}")))
            .insert_header(("origin", "https://box.local"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);

    let r = call_service(&app, poll_req()).await;
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["loginName"], "alice");
    assert_eq!(v["server"], "https://box.local");
    let pw = v["appPassword"].as_str().unwrap().to_owned();

    let r = call_service(
        &app,
        TestRequest::get()
            .uri("/ocs/v1.php/cloud/user?format=json")
            .insert_header(("authorization", basic("alice", &pw)))
            .to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["ocs"]["data"]["id"], "alice");
    assert_eq!(v["ocs"]["data"]["display-name"], "Alice Example");

    let r = call_service(
        &app,
        method("PROPFIND", "/remote.php/dav/files/alice/")
            .insert_header(("authorization", basic("alice", &pw)))
            .insert_header(("depth", "0"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 207);

    let r = call_service(
        &app,
        TestRequest::delete()
            .uri("/ocs/v2.php/core/apppassword")
            .insert_header(("authorization", basic("alice", &pw)))
            .insert_header(("ocs-apirequest", "true"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let r = call_service(
        &app,
        method("PROPFIND", "/remote.php/dav/files/alice/")
            .insert_header(("authorization", basic("alice", &pw)))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 401, "signed out");
}

#[actix_web::test]
async fn the_web_apps_api() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(
        &app,
        as_alice(TestRequest::post().uri("/cloud/api/files/folder"))
            .set_json(serde_json::json!({ "path": "Photos" }))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let r = call_service(
        &app,
        as_alice(TestRequest::put().uri("/cloud/api/files/content?path=Photos%2Fa.jpg"))
            .set_payload("jpeg")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/files?path=Photos")).to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["entries"][0]["name"], "a.jpg");
    assert_eq!(v["entries"][0]["mime"], "image/jpeg");
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/files/media")).to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["entries"].as_array().unwrap().len(), 1);
    let r = call_service(
        &app,
        as_alice(TestRequest::post().uri("/cloud/api/files/delete"))
            .set_json(serde_json::json!({ "paths": ["Photos/a.jpg"] }))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/trash")).to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["entries"][0]["original"], "Photos/a.jpg");
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/files?path=..%2Fbob")).to_request(),
    )
    .await;
    assert_eq!(r.status(), 400);
}

#[actix_web::test]
async fn the_header_is_ignored_unless_trusted() {
    let (_d, c) = cloud();
    let app = init_service(App::new().configure(server::configure(c.clone(), false))).await;
    let r = call_service(
        &app,
        as_alice(method("PROPFIND", "/remote.php/webdav/")).to_request(),
    )
    .await;
    assert_eq!(r.status(), 401);
}

#[actix_web::test]
async fn locks_create_and_guard_a_file() {
    let (_d, c) = cloud();
    let app = app!(c);
    let lockinfo = r#"<?xml version="1.0"?><d:lockinfo xmlns:d="DAV:"><d:lockscope><d:exclusive/></d:lockscope><d:locktype><d:write/></d:locktype><d:owner>finder</d:owner></d:lockinfo>"#;
    let r = call_service(
        &app,
        as_alice(method("LOCK", "/remote.php/webdav/new.txt"))
            .insert_header(("timeout", "Second-600"))
            .set_payload(lockinfo)
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 201);
    let token = h(&r, "lock-token");
    assert!(c.store.stat("alice", "new.txt").is_ok());
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/new.txt"))
            .set_payload("x")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 423);
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/new.txt"))
            .insert_header(("if", format!("({token})")))
            .set_payload("x")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 204);
    let r = call_service(
        &app,
        as_alice(method("UNLOCK", "/remote.php/webdav/new.txt"))
            .insert_header(("lock-token", token.as_str()))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 204);
}

#[actix_web::test]
async fn search_finds_photos_for_the_phone_app() {
    let (_d, c) = cloud();
    let app = app!(c);
    c.store.ensure_home("alice").unwrap();
    c.store.write_bytes("alice", "a.jpg", b"1").unwrap();
    c.store.write_bytes("alice", "b.txt", b"1").unwrap();
    let q = r#"<?xml version="1.0"?>
<d:searchrequest xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">
 <d:basicsearch>
  <d:select><d:prop><d:displayname/><oc:fileid/></d:prop></d:select>
  <d:from><d:scope><d:href>/files/alice</d:href><d:depth>infinity</d:depth></d:scope></d:from>
  <d:where><d:like><d:prop><d:getcontenttype/></d:prop><d:literal>image/%</d:literal></d:like></d:where>
  <d:orderby/>
 </d:basicsearch>
</d:searchrequest>"#;
    let r = call_service(
        &app,
        as_alice(method("SEARCH", "/remote.php/dav/"))
            .insert_header(("content-type", "text/xml"))
            .set_payload(q)
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 207);
    let body = text(r).await;
    assert!(body.contains("a.jpg"));
    assert!(!body.contains("b.txt"));
}

#[actix_web::test]
async fn login_flow_v1_hands_the_phone_app_a_password() {
    let (_d, c) = cloud();
    let app = app!(c);
    // The address the phone app opens in its web view: the connect page.
    let r = call_service(
        &app,
        TestRequest::get()
            .uri("/index.php/login/flow")
            .insert_header(("ocs-apirequest", "true"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 302);
    assert_eq!(h(&r, "location"), "/cloud/connect/v1");

    let grant = |origin: &'static str| {
        as_alice(TestRequest::post().uri("/cloud/api/connect-v1"))
            .insert_header(("origin", origin))
            .insert_header(("x-forwarded-proto", "https"))
            .set_json(
                serde_json::json!({ "client": "Mozilla/5.0 (Android) Nextcloud-android/3.30.0" }),
            )
            .to_request()
    };
    assert_eq!(
        call_service(&app, grant("https://evil.example"))
            .await
            .status(),
        403,
        "another site cannot mint a password"
    );
    let r = call_service(&app, grant("https://box.local")).await;
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["server"], "https://box.local");
    assert_eq!(v["login"], "alice");
    let pw = v["appPassword"].as_str().unwrap().to_owned();

    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/devices")).to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["devices"][0]["name"], "Nextcloud on Android");

    // An app password cannot mint another one.
    let r = call_service(
        &app,
        TestRequest::post()
            .uri("/cloud/api/connect-v1")
            .insert_header(("host", "box.local"))
            .insert_header(("authorization", basic("alice", &pw)))
            .set_json(serde_json::json!({ "client": "x" }))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 403);
}

#[actix_web::test]
async fn an_extension_route_gets_the_same_person_or_the_same_401() {
    use losos_ctl::cloud::auth::Who;
    let (_d, c) = cloud();
    let app = init_service(
        App::new()
            .configure(server::configure(c.clone(), true))
            .route(
                "/cloud/api/x/whoami",
                actix_web::web::get()
                    .to(|who: Who| async move { HttpResponse::Ok().body(who.login) }),
            ),
    )
    .await;
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/x/whoami")).to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    assert_eq!(text(r).await, "alice");
    let r = call_service(
        &app,
        TestRequest::get().uri("/cloud/api/x/whoami").to_request(),
    )
    .await;
    assert_eq!(r.status(), 401);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["code"], "signIn");
}

#[actix_web::test]
async fn name_search_is_per_person_newest_first_and_capped() {
    let (_d, c) = cloud();
    let app = app!(c);
    for (who, name) in [
        ("alice", "budget 2025.ods"),
        ("alice", "budget 2026.ods"),
        ("bob", "budget bob.ods"),
    ] {
        let r = call_service(
            &app,
            TestRequest::put()
                .uri(&format!(
                    "/cloud/api/files/content?path={}",
                    name.replace(' ', "%20")
                ))
                .insert_header(("x-losos-cloud-user", who))
                .insert_header(("host", "box.local"))
                .set_payload("x")
                .to_request(),
        )
        .await;
        assert!(r.status().is_success(), "{name}: {}", r.status());
        std::thread::sleep(std::time::Duration::from_millis(1100));
    }
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/files/search?q=budget&limit=1")).to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    let names: Vec<&str> = v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["budget 2026.ods"]);
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/files/search?q=budget")).to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(
        v["entries"].as_array().unwrap().len(),
        2,
        "bob's file is bob's"
    );
}

#[actix_web::test]
async fn a_name_with_accents_reaches_the_person() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(
        &app,
        TestRequest::get()
            .uri("/cloud/api/me")
            .insert_header(("x-losos-cloud-user", "eva"))
            .insert_header((
                "x-losos-cloud-name",
                actix_web::http::header::HeaderValue::from_bytes("Eva Kováč".as_bytes()).unwrap(),
            ))
            .insert_header(("host", "box.local"))
            .to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["name"], "Eva Kováč");
}

/// Office over the cloud's own files: native LosOS Office capability,
/// open, and import routing. Legacy formats are imported into native
/// files instead of edited in place.
#[actix_web::test]
async fn office_opens_and_imports_a_cloud_document() {
    use losos_ctl::cloud::office::CloudFiles;
    use losos_ctl::office::actix::Sessions;

    let (_d, c) = cloud();
    let files = Arc::new(CloudFiles { cloud: c.clone() });
    let _ = c.office.set(Arc::new(Sessions::new(files)));
    c.store.ensure_home("alice").unwrap();
    let doc = c
        .store
        .write_bytes("alice", "Plan.docx", b"version one")
        .unwrap()
        .entry;
    let native = c
        .store
        .write_bytes("alice", "Note.paper", b"paper")
        .unwrap()
        .entry;
    c.store.write_bytes("alice", "archive.xyz", b"x").unwrap();
    let app = app!(c);

    // Native Office capabilities are available to signed-in users.
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/office/extensions")).to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    let exts = v["extensions"].as_array().unwrap();
    assert!(
        exts.iter()
            .any(|e| e["extension"] == "docx" && e["mode"] == "import"),
        "docx should be importable: {v}"
    );
    assert!(
        exts.iter()
            .any(|e| e["extension"] == "paper" && e["mode"] == "native" && e["edit"] == true),
        "paper should be natively editable: {v}"
    );

    // Nobody signed in, another site, someone else's file, an unsupported
    // type: refused.
    let open = |id: String| {
        TestRequest::post()
            .uri("/cloud/api/office/open")
            .insert_header(("origin", "https://box.local"))
            .set_json(serde_json::json!({ "fileId": id }))
    };
    let r = call_service(&app, open(doc.id.to_string()).to_request()).await;
    assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
    let r = call_service(
        &app,
        as_alice(open(doc.id.to_string()))
            .insert_header(("origin", "https://evil.example"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::FORBIDDEN);
    let r = call_service(
        &app,
        open(doc.id.to_string())
            .insert_header(("x-losos-cloud-user", "bob"))
            .insert_header(("host", "box.local"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::NOT_FOUND);
    let xyz = c.store.stat("alice", "archive.xyz").unwrap();
    let r = call_service(&app, as_alice(open(xyz.id.to_string())).to_request()).await;
    assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // A legacy document is offered for import, not in-place editing.
    let r = call_service(&app, as_alice(open(doc.id.to_string())).to_request()).await;
    assert_eq!(r.status(), 200);
    let session: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(session["kind"], "import");
    assert_eq!(session["name"], "Plan.docx");
    assert_eq!(session["extension"], "docx");
    assert_eq!(session["importTarget"], "paper");

    // A native document opens in the native editor model.
    let r = call_service(&app, as_alice(open(native.id.to_string())).to_request()).await;
    assert_eq!(r.status(), 200);
    let session: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(session["kind"], "native");
    assert_eq!(session["name"], "Note.paper");
    assert_eq!(session["writable"], true);
    assert_eq!(session["extension"], "paper");

    // Import creates a native copy beside the original.
    let r = call_service(
        &app,
        as_alice(
            TestRequest::post()
                .uri("/cloud/api/office/import")
                .set_json(serde_json::json!({ "fileId": doc.id.to_string() })),
        )
        .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let imported: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(imported["kind"], "paper");
    assert!(
        imported["name"].as_str().unwrap().ends_with(".paper"),
        "expected .paper import: {imported}"
    );
    let created = c
        .store
        .stat("alice", imported["name"].as_str().unwrap())
        .unwrap();
    let bytes = c
        .store
        .read_bytes("alice", imported["name"].as_str().unwrap())
        .unwrap();
    assert!(!bytes.is_empty());
    assert!(created.id > 0);
}

/// A MOVE whose source is missing or sits inside the destination used to
/// send the destination to the trash before it failed.
#[actix_web::test]
async fn a_failed_move_leaves_the_destination_alone() {
    let (_d, c) = cloud();
    let app = app!(c);
    for (verb, path, body) in [
        ("MKCOL", "/remote.php/webdav/a", ""),
        ("MKCOL", "/remote.php/webdav/a/b", ""),
        ("PUT", "/remote.php/webdav/a/b/f.txt", "inner"),
        ("PUT", "/remote.php/webdav/keep.txt", "important"),
    ] {
        let r = call_service(
            &app,
            as_alice(method(verb, path)).set_payload(body).to_request(),
        )
        .await;
        assert!(r.status().is_success(), "{verb} {path}");
    }
    let r = call_service(
        &app,
        as_alice(method("MOVE", "/remote.php/webdav/missing.txt"))
            .insert_header(("destination", "http://box.local/remote.php/webdav/keep.txt"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 404);
    let r = call_service(
        &app,
        as_alice(method("MOVE", "/remote.php/webdav/a/b"))
            .insert_header(("destination", "http://box.local/remote.php/webdav/a"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 403);
    let r = call_service(
        &app,
        as_alice(method("COPY", "/remote.php/webdav/a/b"))
            .insert_header(("destination", "http://box.local/remote.php/webdav/a"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 403);
    for (path, want) in [("keep.txt", "important"), ("a/b/f.txt", "inner")] {
        let r = call_service(
            &app,
            as_alice(method("GET", &format!("/remote.php/webdav/{path}"))).to_request(),
        )
        .await;
        assert_eq!(r.status(), 200, "{path}");
        assert_eq!(text(r).await, want);
    }
}

/// A file time past the year 9999 (`X-OC-Mtime` comes from the client)
/// panicked the date formatter and closed the connection of every listing
/// of its folder.
#[actix_web::test]
async fn a_far_future_file_time_does_not_break_the_listing() {
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(
        &app,
        as_alice(method("PUT", "/remote.php/webdav/future.txt"))
            .insert_header(("x-oc-mtime", "99999999999999999"))
            .set_payload("x")
            .to_request(),
    )
    .await;
    assert!(r.status().is_success());
    let r = call_service(
        &app,
        as_alice(method("PROPFIND", "/remote.php/webdav/"))
            .insert_header(("depth", "1"))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 207);
    assert!(text(r).await.contains("Fri, 31 Dec 9999 23:59:59 GMT"));
}

/// Ticking a folder and something inside it deletes both without an error.
#[actix_web::test]
async fn deleting_a_folder_and_its_content_together_works() {
    let (_d, c) = cloud();
    let app = app!(c);
    for (verb, path) in [
        ("MKCOL", "/remote.php/webdav/m"),
        ("PUT", "/remote.php/webdav/m/f.txt"),
        ("PUT", "/remote.php/webdav/z.txt"),
    ] {
        let body = if verb == "MKCOL" { "" } else { "1" };
        let r = call_service(
            &app,
            as_alice(method(verb, path)).set_payload(body).to_request(),
        )
        .await;
        assert!(r.status().is_success(), "{verb} {path}");
    }
    let r = call_service(
        &app,
        as_alice(TestRequest::post().uri("/cloud/api/files/delete"))
            .set_json(serde_json::json!({ "paths": ["m", "m/f.txt", "z.txt"] }))
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["trashed"].as_array().unwrap().len(), 2);
    let r = call_service(
        &app,
        as_alice(TestRequest::get().uri("/cloud/api/files?path=")).to_request(),
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert!(v["entries"].as_array().unwrap().is_empty());
}

#[actix_web::test]
async fn a_new_office_document_is_packed_by_the_box() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("skipping: no xz");
        return;
    }
    let (_d, c) = cloud();
    let app = app!(c);
    let put = |path: &str, body: &'static str| {
        as_alice(TestRequest::put().uri(&format!(
            "/cloud/api/files/content?path={}&ifNew=1&pack=1",
            path.replace(' ', "%20")
        )))
        .set_payload(body)
        .to_request()
    };
    let r = call_service(
        &app,
        put("Untitled document.paperx", "# Untitled document\n"),
    )
    .await;
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["name"], "Untitled document.paperx");
    assert_eq!(v["mime"], "application/vnd.losos.paper+tar+xz");

    let r = call_service(
        &app,
        as_alice(
            TestRequest::get().uri("/cloud/api/files/content?path=Untitled%20document.paperx"),
        )
        .to_request(),
    )
    .await;
    let bytes = read_body(r).await;
    let package = losos_ctl::office::archive::unpack(&bytes).unwrap();
    assert_eq!(package.kind, losos_ctl::office::archive::Kind::Paper);
    assert_eq!(package.name, "Untitled document");
    assert_eq!(package.document, "# Untitled document\n");

    // Taken: the page numbers the next name, as for any upload.
    let r = call_service(&app, put("Untitled document.paperx", "# Again\n")).await;
    assert_eq!(r.status(), StatusCode::PRECONDITION_FAILED);
    let v: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(v["code"], "exists");

    // A presentation packs as one, and only a packed name is packed.
    let r = call_service(&app, put("Deck.slidesx", "<Slide>\n# Hi\n</Slide>\n")).await;
    assert_eq!(r.status(), 200);
    let r = call_service(&app, put("Notes.paper", "# Plain\n")).await;
    assert_eq!(r.status(), StatusCode::BAD_REQUEST);
}
