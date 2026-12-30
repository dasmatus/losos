//! What is read out of a body and what a failure is answered with.

use alloc::string::ToString;

use serde_json::json;

use crate::answer::Answer;
use crate::field::Field;
use crate::loopback::Loopback;
use crate::refusal::Refusal;
use crate::upload::Upload;

#[test]
fn a_field_of_the_wrong_kind_is_missing() {
    let doc = json!({ "name": 3, "count": -1, "units": "250000", "part": "2.5" });
    assert_eq!(Field::text(&doc, "name"), None);
    assert_eq!(Field::number(&doc, "count"), None);
    assert_eq!(Field::units(&doc, "units"), Some(250_000));
    assert_eq!(Field::units(&doc, "part"), None);
    assert!(Field::named(br#"{"name": 3}"#).is_none());
    assert_eq!(Field::named(br#"{"name": " eva "}"#).unwrap().0, "eva");
}

#[test]
fn an_order_id_is_32_lower_case_hex_digits() {
    let id = "0123456789abcdef0123456789abcdef";
    assert_eq!(Field::order_id(&json!({ "order_id": id })), Some(id));
    for bad in ["0123", "0123456789ABCDEF0123456789ABCDEF"] {
        assert_eq!(Field::order_id(&json!({ "order_id": bad })), None);
    }
}

#[test]
fn a_file_name_is_percent_encoded() {
    assert_eq!(Field::percent("a b/ň.pdf"), "a%20b%2F%C5%88.pdf");
}

#[test]
fn a_refusal_keeps_its_words_under_any_context() {
    let error = anyhow::Error::new(losos_people_core::account_errors::WrongPassword)
        .context("asking LosOS Cloud");
    let answer = Refusal::new(&error).answer();
    assert_eq!(answer.status(), 401);
    let why = losos_people_core::account_errors::WrongPassword;
    assert_eq!(answer.body()["error"], why.to_string());
}

#[test]
fn an_unknown_error_tells_the_client_nothing() {
    let error = anyhow::anyhow!("reading /var/lib/losos/state.json");
    let body = json!({ "error": "command failed; see the lososd journal" });
    assert_eq!(Refusal::new(&error).answer(), Answer::new(500, body));
}

#[test]
fn a_wait_says_how_long() {
    let error = anyhow::Error::new(losos_people_core::account_errors::Throttled);
    let answer = Refusal::new(&error).answer();
    assert_eq!((answer.status(), answer.retry_after()), (429, Some(30)));
}

#[test]
fn an_edge_refusal_carries_the_flag_its_pane_reads() {
    let error = anyhow::Error::new(losos_edge_core::EdgeRequired::new("losos.sharingMyStorage"));
    let answer = Refusal::new(&error).answer();
    assert_eq!(answer.status(), 409);
    assert_eq!(answer.body()["edgeRequired"], true);
    assert_eq!(answer.body()["setting"], "losos.sharingMyStorage");
}

#[test]
fn a_get_reaches_only_what_reads() {
    assert_eq!(Loopback::refusal(true, false, "GET").unwrap().status(), 403);
    assert_eq!(
        Loopback::refusal(false, true, "POST").unwrap().status(),
        405
    );
    assert!(Loopback::refusal(false, true, "GET").is_none());
    assert!(Loopback::refusal(false, false, "POST").is_none());
}

#[test]
fn a_write_that_ran_out_of_time_has_an_unknown_outcome() {
    let said = |method, timed_out| Loopback::failed(method, timed_out).body()["error"].to_string();
    assert!(said("POST", true).contains("outcome is unknown"));
    assert!(!said("GET", true).contains("unknown"));
    assert!(!said("POST", false).contains("unknown"));
}

#[test]
fn only_a_document_that_came_is_kept_as_text() {
    let html = Some("text/html; charset=utf-8");
    assert_eq!(Loopback::document(200, html, b"{}"), Some(json!("{}")));
    assert_eq!(Loopback::document(404, html, b"{}"), None);
    assert_eq!(
        Loopback::document(200, Some("application/json"), b"{}"),
        None
    );
}

#[test]
fn the_edges_refusal_of_an_image_keeps_the_status_the_owner_can_act_on() {
    assert_eq!(
        Upload::stored(200, r#"{"upload_id":"u"}"#).unwrap()["upload_id"],
        "u"
    );
    for (edge, said) in [(413, 413), (404, 400), (500, 502), (200, 502)] {
        assert_eq!(Upload::stored(edge, "no").unwrap_err().status(), said);
    }
}
