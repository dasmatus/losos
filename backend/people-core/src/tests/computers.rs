//! Names of computers and the answers to their requests for a credential.

use alloc::string::{String, ToString};

use crate::computer_name::ComputerName;
use crate::http_answer::HttpAnswer;
use crate::minted::Minted;

#[test]
fn device_names_are_short_and_plain() {
    assert_eq!(ComputerName::check("  laptop ").unwrap(), "laptop");
    assert!(ComputerName::check("Jana's").is_err());
    assert!(ComputerName::check("work-pc_2.lan").is_ok());
    assert!(ComputerName::check("").is_err());
    assert!(ComputerName::check("a\r\nX-Evil: 1").is_err());
    assert!(ComputerName::check("a/b").is_err());
    assert!(ComputerName::check(&"x".repeat(ComputerName::most_chars() + 1)).is_err());
}

#[test]
fn answers_split_into_status_and_body() {
    let raw = b"HTTP/1.0 201 Created\r\nContent-Type: application/json\r\n\r\n{\"sha1\":\"abc\"}";
    assert_eq!(
        HttpAnswer::read(raw),
        Some(HttpAnswer {
            status: 201,
            body: "{\"sha1\":\"abc\"}".to_string()
        })
    );
    assert_eq!(
        HttpAnswer::read(b"HTTP/1.1 204 No Content\r\n\r\n"),
        Some(HttpAnswer {
            status: 204,
            body: String::new()
        })
    );
    assert_eq!(HttpAnswer::read(b"garbage"), None);
}

#[test]
fn cloud_answers_mean_what_the_client_needs() {
    let ok = r#"{"ocs":{"meta":{"status":"ok"},"data":{"apppassword":"Abc-123"}}}"#;
    assert_eq!(
        Minted::app_password(200, ok),
        Minted::Credential("Abc-123".into())
    );
    assert_eq!(Minted::app_password(401, ""), Minted::Rejected);
    assert_eq!(Minted::app_password(429, ""), Minted::Throttled);
    assert!(matches!(
        Minted::app_password(200, "{}"),
        Minted::Unavailable(_)
    ));
    assert!(matches!(
        Minted::app_password(503, ""),
        Minted::Unavailable(_)
    ));
}

#[test]
fn git_answers_mean_what_the_client_needs() {
    let ok = r#"{"id":2,"name":"LosOS on laptop","token":"e617fd66","last_eight":"e617fd66","scopes":["read:user","write:repository"]}"#;
    assert_eq!(
        Minted::token(200, ok),
        Minted::Credential("e617fd66".into())
    );
    assert!(matches!(Minted::token(201, "{}"), Minted::Unavailable(_)));
    assert!(matches!(Minted::token(403, ""), Minted::Unavailable(_)));
}
