//! A diagram is packed with its pictures, and opened from its package.

use super::*;
use losos_ctl::office::archive::{unpack, Kind};

fn no_xz() -> bool {
    let missing = std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err();
    if missing {
        eprintln!("skipping: no xz");
    }
    missing
}

fn canvas(files: &[&str]) -> String {
    let nodes: Vec<_> = files
        .iter()
        .map(|file| serde_json::json!({ "type": "file", "file": file }))
        .collect();
    serde_json::json!({ "nodes": nodes, "edges": [] }).to_string()
}

fn put(query: &str, body: impl Into<actix_web::web::Bytes>) -> TestRequest {
    as_alice(TestRequest::put().uri(&format!("/cloud/api/files/content?path={query}")))
        .set_payload(body)
}

fn get(uri: &str) -> TestRequest {
    as_alice(TestRequest::get().uri(uri))
}

#[actix_web::test]
async fn a_saved_diagram_carries_its_pictures() {
    if no_xz() {
        return;
    }
    let (_d, c) = cloud();
    let app = app!(c);
    let r = call_service(&app, put("cat.png", "MEOW").to_request()).await;
    assert_eq!(r.status(), 200);

    let first = put(
        "Plan.canvasx&ifNew=1&pack=1",
        canvas(&["cat.png", "gone.png"]),
    );
    let r = call_service(&app, first.to_request()).await;
    assert_eq!(r.status(), 200);
    let entry: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(entry["mime"], "application/vnd.losos.canvas+tar+xz");

    // The page reads the text alone, under the file's own version.
    let r = call_service(
        &app,
        get("/cloud/api/files/content?path=Plan.canvasx&unpack=1").to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    assert_eq!(
        h(&r, "etag").trim_matches('"'),
        entry["etag"].as_str().unwrap()
    );
    let document = text(r).await;
    assert!(document.contains("media/cat.png"), "{document}");
    assert!(document.contains("\"gone.png\""), "{document}");

    // Its picture is still there once the one in LosOS Cloud is not.
    let r = call_service(
        &app,
        method("DELETE", "/remote.php/webdav/cat.png")
            .insert_header(("x-losos-cloud-user", "alice"))
            .insert_header(("host", "box.local"))
            .to_request(),
    )
    .await;
    assert!(r.status().is_success(), "{}", r.status());
    let r = call_service(
        &app,
        put("Plan.canvasx&pack=1", document.clone()).to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let copy = put("Copy.canvasx&ifNew=1&pack=1&from=Plan.canvasx", document);
    assert_eq!(call_service(&app, copy.to_request()).await.status(), 200);
    for name in ["Plan", "Copy"] {
        let uri = format!("/cloud/api/files/content?path={name}.canvasx");
        let bytes = read_body(call_service(&app, get(&uri).to_request()).await).await;
        let package = unpack(&bytes).unwrap();
        assert_eq!(package.kind(), Kind::Canvas);
        assert_eq!(package.media()[0], ("cat.png".into(), b"MEOW".to_vec()));
    }
    let uri = format!("/cloud/api/office/media/{}/cat.png", entry["id"]);
    let r = call_service(&app, get(&uri).to_request()).await;
    assert_eq!(h(&r, "content-type"), "image/png");
}

#[actix_web::test]
async fn a_diagram_is_packed_and_opened_without_being_kept() {
    if no_xz() {
        return;
    }
    let (_d, c) = cloud();
    let app = app!(c);
    let ask = |uri: &str| as_alice(TestRequest::post().uri(uri));
    let loose = serde_json::json!({
        "name": "Week.canvasx",
        "document": canvas(&["media/dog.png"]),
        "media": [{ "name": "dog.png", "data": "V09PRg==" }],
    });
    let r = call_service(
        &app,
        ask("/cloud/api/files/pack").set_json(&loose).to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let packed = read_body(r).await;
    let r = call_service(
        &app,
        ask("/cloud/api/files/unpack")
            .set_payload(packed)
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), 200);
    let open: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
    assert_eq!(
        open["media"],
        serde_json::json!([{ "name": "dog.png", "mime": "image/png", "data": "V09PRg==" }])
    );
    assert_eq!(open["document"], loose["document"]);

    // Neither a file that is no package nor a name that is no diagram's.
    let r = call_service(
        &app,
        ask("/cloud/api/files/unpack")
            .set_payload("not xz")
            .to_request(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::BAD_REQUEST);
    let paper = serde_json::json!({ "name": "a.paperx", "document": "# A" });
    let r = call_service(
        &app,
        ask("/cloud/api/files/pack").set_json(&paper).to_request(),
    )
    .await;
    assert_eq!(r.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn another_persons_pictures_are_never_packed() {
    if no_xz() {
        return;
    }
    let (_d, c) = cloud();
    let app = app!(c);
    let eva = TestRequest::put()
        .uri("/cloud/api/files/content?path=eva.png")
        .insert_header(("x-losos-cloud-user", "eva"))
        .insert_header(("host", "box.local"))
        .set_payload("EVA");
    assert_eq!(call_service(&app, eva.to_request()).await.status(), 200);
    let named = canvas(&["eva.png", "../eva/files/eva.png", "/eva.png"]);
    let r = call_service(&app, put("Mine.canvasx&ifNew=1&pack=1", named).to_request()).await;
    assert_eq!(r.status(), 200);
    let r = call_service(
        &app,
        get("/cloud/api/files/content?path=Mine.canvasx").to_request(),
    )
    .await;
    assert_eq!(unpack(&read_body(r).await).unwrap().media().as_slice(), []);
}
