//! A new office document is packed by the box.

use super::*;

mod diagram;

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
    assert_eq!(package.kind(), losos_ctl::office::archive::Kind::Paper);
    assert_eq!(*package.name(), "Untitled document");
    assert_eq!(*package.document(), "# Untitled document\n");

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
