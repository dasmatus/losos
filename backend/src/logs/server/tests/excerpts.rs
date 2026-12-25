use super::*;

#[actix_web::test]
async fn excerpts_are_for_the_box_alone() {
    let dir = tempfile::tempdir().unwrap();
    let r = reader(dir.path());
    let app = app!(r);
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/internal/logs/excerpt?unit=lososd")
            .insert_header(("x-losos-front", "1"))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 404);
    let body = test::call_and_read_body(
        &app,
        test::TestRequest::get()
            .uri("/internal/logs/excerpt?unit=lososd&until=1761739201000000&lines=10")
            .to_request(),
    )
    .await;
    let body = String::from_utf8(body.to_vec()).unwrap();
    assert!(
        body.contains("lososd.service[42] info: token=[hidden] up"),
        "{body}"
    );
    let args = std::fs::read_to_string(dir.path().join("args")).unwrap();
    assert!(args.contains("--until=@1761739201"), "{args}");
    assert!(!args.contains("--boot"), "{args}");
}
