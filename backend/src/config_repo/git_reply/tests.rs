use serde_json::json;

use super::super::{classify, Answer};
use super::GitReply;

fn read(status: u16, body: &str) -> Answer {
    let (status, body) = GitReply::read("repo", status, body);
    classify(status, &body)
}

fn refused(status: u16) -> String {
    json!({ "data": null, "errors": [
        { "message": "The name is taken.", "path": ["repo"], "extensions": { "status": status } },
    ]})
    .to_string()
}

#[test]
fn an_answer_is_what_the_field_holds() {
    let body = r#"{"data":{"repo":{"chat_room":null}}}"#;
    assert_eq!(read(200, body), Answer::Ok(json!({ "chat_room": null })));
}

#[test]
fn a_refused_field_keeps_its_routes_status_and_sentence() {
    assert_eq!(read(200, &refused(404)), Answer::Missing);
    assert_eq!(read(200, &refused(409)), Answer::Exists);
    let message = "The name is taken.".to_string();
    assert_eq!(
        read(200, &refused(422)),
        Answer::Refused {
            status: 422,
            message
        }
    );
}

#[test]
fn a_refused_request_keeps_the_http_status() {
    let body = r#"{"errors":[{"message":"The token is not one this box made."}]}"#;
    let message = "The token is not one this box made.".to_string();
    assert_eq!(
        read(401, body),
        Answer::Refused {
            status: 401,
            message
        }
    );
    assert_eq!(read(404, ""), Answer::Missing);
}

#[test]
fn what_is_no_answer_is_never_a_success() {
    for body in [
        "",
        "<html>",
        "{}",
        r#"{"errors":[{"message":"no such field"}]}"#,
    ] {
        assert!(matches!(read(200, body), Answer::Refused { .. }), "{body}");
    }
}
