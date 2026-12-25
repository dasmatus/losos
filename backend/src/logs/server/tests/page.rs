use super::*;

#[actix_web::test]
async fn the_page_works_without_lososd() {
    let key = SpareKey::Given.text();
    let dir = tempfile::tempdir().unwrap();
    let r = reader(dir.path());
    let app = app!(r);
    // Nobody: the spare-key form, and no LosOS Login while lososd is away.
    let res = test::call_service(&app, test::TestRequest::get().uri(pane::PATH).to_request()).await;
    assert_eq!(res.status(), 401);
    let body = String::from_utf8(test::read_body(res).await.to_vec()).unwrap();
    assert!(body.contains("action=\"/basic/settings/logs/key\""));
    assert!(!body.contains("/basic/sign-in?next="));

    // The spare key.
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(pane::PATH)
            .insert_header(("Authorization", format!("Bearer {key}")))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 200);
    let body = String::from_utf8(test::read_body(res).await.to_vec()).unwrap();
    assert!(body.contains("data-slot=\"log-line\""));
    assert!(body.contains("token=[hidden] up"));
    assert!(!body.contains("s3cr3t"));
    assert!(!body.contains(key));
    // lososd is down, and the page says so.
    assert!(body.contains("unit=lososd&amp;priority=6&amp;span=boot"));
    assert!(body.contains("role=\"alert\""));

    // Following asks again by itself.
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("{}?unit=lososd&follow=1", pane::PATH))
            .insert_header(("Authorization", format!("Bearer {key}")))
            .to_request(),
    )
    .await;
    let body = String::from_utf8(test::read_body(res).await.to_vec()).unwrap();
    assert!(body.contains("http-equiv=\"refresh\""), "{body}");
    assert!(body.contains("data-slot=\"log-following\""));
}

#[actix_web::test]
async fn a_person_who_is_not_an_administrator_is_told_so() {
    let dir = tempfile::tempdir().unwrap();
    let r = reader(dir.path());
    let app = app!(r);
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(pane::PATH)
            .insert_header(("Remote-User", "guest"))
            .insert_header(("Remote-Groups", "losos-viewers"))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 403);
    let body = String::from_utf8(test::read_body(res).await.to_vec()).unwrap();
    assert!(!body.contains("data-slot=\"log-line\""));
}

#[actix_web::test]
async fn the_spare_key_signs_in() {
    let key = SpareKey::Given.text();
    let dir = tempfile::tempdir().unwrap();
    let r = reader(dir.path());
    let app = app!(r);
    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/basic/settings/logs/key")
            .insert_header(("content-type", "application/x-www-form-urlencoded"))
            .set_payload(format!(
                "next=%2Fbasic%2Fsettings%2Flogs%3Funit%3Dlososd&key={key}"
            ))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 303);
    assert_eq!(
        res.headers().get(header::LOCATION).unwrap(),
        "/basic/settings/logs?unit=lososd"
    );
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(cookie.starts_with(&format!("losos_spare={key}; Path=/basic;")));

    // Somewhere else is never where it goes.
    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/basic/settings/logs/key")
            .set_payload(format!("next=https%3A%2F%2Fevil.example%2F&key={key}"))
            .to_request(),
    )
    .await;
    assert_eq!(res.headers().get(header::LOCATION).unwrap(), pane::PATH);

    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/basic/settings/logs/key")
            .set_payload("next=&key=nope")
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 401);
    assert!(res.headers().get(header::SET_COOKIE).is_none());

    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/basic/settings/logs/key")
            .insert_header(("Sec-Fetch-Site", "cross-site"))
            .set_payload(format!("key={key}"))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 403);
}
