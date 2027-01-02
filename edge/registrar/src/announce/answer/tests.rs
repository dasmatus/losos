use super::{AnswerFile, Said};
use reqwest::StatusCode;
use serde_json::{json, Value};

fn said(said: &Said) -> Value {
    serde_json::to_value(said).unwrap()
}

#[test]
fn an_edge_manages_boxes_unless_it_says_it_does_not() {
    let url = "http://edge.local:8443";
    let old = said(&Said::taken(url, None));
    assert_eq!(
        old,
        json!({ "url": url, "taken": true, "manages": true, "status": null })
    );
    let plain = Said::taken(url, Some(r#"{"manages":false}"#));
    assert_eq!(said(&plain)["manages"], false);
    let other = Said::taken(url, Some(r#"{"signIn":true}"#));
    assert_eq!(said(&other)["manages"], true);
}

#[test]
fn the_file_holds_the_last_answer_and_comes_back_when_it_is_taken_away() {
    let name = crate::identity::random_hex(8).unwrap();
    let file = std::env::temp_dir().join(format!("losos-answer-{name}.json"));
    let path = file.to_str().unwrap();
    let read = || serde_json::from_slice::<Value>(&std::fs::read(&file).unwrap()).unwrap();
    let keeper = AnswerFile::default();

    let refusal = Said::refused("http://edge.local:8443", Some(StatusCode::CONFLICT));
    keeper.keep(Some(path), refusal);
    assert_eq!(read()["status"], 409);
    assert_eq!(read()["taken"], false);

    let taken = Said::taken("http://edge.local:8443", None);
    keeper.keep(Some(path), taken.clone());
    assert_eq!(read()["taken"], true);

    // lososd takes it away when the box moves to another edge.
    std::fs::remove_file(&file).unwrap();
    keeper.keep(Some(path), taken);
    assert_eq!(read()["taken"], true);
    std::fs::remove_file(&file).unwrap();
}
