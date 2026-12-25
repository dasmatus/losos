use super::*;
use actix_web::test::TestRequest;

fn refused(req: &TestRequestOf) -> u16 {
    let request = match req {
        TestRequestOf::Get(uri) => TestRequest::get().uri(uri),
        TestRequestOf::Post(kind) => TestRequest::post().insert_header(("content-type", *kind)),
    };
    Endpoint::asked(&request.to_http_request(), br#"{"query":"{ a }"}"#)
        .map_or_else(|why| Endpoint::refused(why).status().as_u16(), |_| 200)
}

enum TestRequestOf {
    Get(&'static str),
    Post(&'static str),
}

#[test]
fn a_post_is_json_and_nothing_a_form_can_send() {
    assert_eq!(refused(&TestRequestOf::Post("application/json")), 200);
    let spelled = "application/json; charset=utf-8";
    assert_eq!(refused(&TestRequestOf::Post(spelled)), 200);
    for kind in ["text/plain", "application/x-www-form-urlencoded", ""] {
        assert_eq!(refused(&TestRequestOf::Post(kind)), 415, "{kind}");
    }
}

#[test]
fn a_get_asks_in_its_query_string_and_writes_nothing() {
    assert_eq!(refused(&TestRequestOf::Get("/g?query=%7B%20a%20%7D")), 200);
    assert_eq!(refused(&TestRequestOf::Get("/g")), 400);
    let writes = "/g?query=mutation%20%7B%20a%20%7D";
    assert_eq!(refused(&TestRequestOf::Get(writes)), 405);
}
