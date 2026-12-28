use super::*;
use actix_web::test::TestRequest;

#[test]
fn cross_site_writes_are_refused_and_same_site_ones_pass() {
    let r = TestRequest::post()
        .insert_header(("host", "box.local"))
        .insert_header(("origin", "https://evil.example"))
        .to_http_request();
    assert!(cross_site(&r));
    let r = TestRequest::post()
        .insert_header(("host", "box.local"))
        .insert_header(("origin", "https://box.local"))
        .to_http_request();
    assert!(!cross_site(&r));
    let r = TestRequest::post()
        .insert_header(("host", "box.local"))
        .to_http_request();
    assert!(!cross_site(&r), "no Origin: not a browser");
    let r = TestRequest::get()
        .insert_header(("host", "box.local"))
        .insert_header(("origin", "https://evil.example"))
        .to_http_request();
    assert!(!cross_site(&r), "a GET changes nothing");
    let forwarded = |site| {
        TestRequest::post()
            .insert_header(("host", "box.local"))
            .insert_header(("origin", "https://box.local:8443"))
            .insert_header(("sec-fetch-site", site))
            .to_http_request()
    };
    assert!(!cross_site(&forwarded("same-origin")));
    // Another port of the box is an app of its own.
    assert!(cross_site(&forwarded("same-site")));
}
