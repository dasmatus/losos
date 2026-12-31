//! Whole attempts.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_states::State;
use serde_json::json;

use super::pretend::Pretend;
use crate::{Hands, Kind, Model};

fn said(answer: &str) -> String {
    json!({ "type": "text", "part": { "text": answer } }).to_string()
}

fn fix() -> String {
    let change =
        json!({ "service": "service-1", "set": "environment", "name": "MODE", "to": "production" });
    said(&json!({ "cause": "MODE is wrong", "changes": [change] }).to_string())
}

fn limit(next: u64) -> String {
    json!({ "type": "limit", "message": "Free usage limit reached", "next": next }).to_string()
}

fn ended(state: State, code: &str) -> (State, String) {
    (state, code.to_string())
}

#[test]
fn a_private_registry_never_starts_opencode() {
    for image in ["registry.example.com/wiki:1", "losos-held:1"] {
        let pretend = Pretend::new(image, &[fix()]);
        assert_eq!(pretend.run().0, State::Refused);
        assert!(
            pretend.asked().is_empty() && pretend.did().borrow().is_empty(),
            "{image}"
        );
    }
    for status in [0, 401, 403, 404, 429, 500] {
        let mut pretend = Pretend::new("ghcr.io/team/wiki:1", &[fix()]);
        pretend.set_registry(status);
        assert_eq!(pretend.run().0, State::Refused, "{status}");
        assert!(pretend.asked().is_empty(), "{status}");
        assert_eq!(*pretend.did().borrow(), ["fetch"], "{status}");
    }
}

#[test]
fn a_container_that_does_not_start_is_not_the_models_fault() {
    let mut pretend = Pretend::new("nginx:1", &[fix()]);
    pretend.set_is_stuck(true);
    assert_eq!(pretend.run(), ended(State::Failed, "notStarted"));
    assert_eq!(pretend.asked().len(), 1);
    let next = pretend.book().borrow().rests().next(1000);
    assert_eq!(next, pretend.asked().first().copied());
}

#[test]
fn a_change_that_helps_stays() {
    let pretend = Pretend::new("nginx:1", &[fix()]);
    assert_eq!(pretend.run(), ended(State::Done, "repaired"));
    assert_eq!(*pretend.did().borrow(), ["fetch", "save", "forget"]);
}

#[test]
fn a_change_that_does_not_help_goes_back() {
    let mut pretend = Pretend::new("nginx:1", &[fix()]);
    pretend.set_works(false);
    assert_eq!(pretend.run(), ended(State::Failed, "noHelp"));
    assert_eq!(*pretend.did().borrow(), ["fetch", "save", "restore"]);
}

#[test]
fn the_next_model_is_asked_until_one_answers() {
    let pretend = Pretend::new("nginx:1", &[limit(9_000_000), String::new(), fix()]);
    assert_eq!(pretend.run(), ended(State::Done, "repaired"));
    assert_eq!(pretend.asked(), Model::all()[..3]);
    let book = pretend.book().borrow();
    assert_eq!(book.rests().until(Model::DeepSeekFlash, 1000), Some(9000));
    assert_eq!(book.asks_left(1000), 17);
}

#[test]
fn when_every_model_refuses_the_box_waits() {
    let limits: Vec<String> = (0..9).map(|_| limit(9_000_000)).collect();
    let pretend = Pretend::new("nginx:1", &limits);
    assert_eq!(pretend.run(), ended(State::Waiting, "modelLimit"));
    assert_eq!(pretend.asked().len(), Model::all().len());
    assert_eq!(pretend.run(), ended(State::Waiting, "modelLimit"));
    assert_eq!(pretend.asked().len(), Model::all().len());
    pretend.now().set(9000);
    pretend.answers().replace([fix()].into());
    assert_eq!(pretend.run(), ended(State::Done, "repaired"));
}

#[test]
fn bad_answers_are_not_followed() {
    let shell = json!({ "type": "tool_use", "part": { "tool": "bash" } }).to_string();
    let weak = fix().replace("MODE\\\"", "MODE_PASSWORD\\\"");
    let pretend = Pretend::new("nginx:1", &[shell, said("no"), weak, fix()]);
    assert_eq!(pretend.run(), ended(State::Refused, "notFollowed"));
    assert_eq!(*pretend.did().borrow(), ["fetch"]);
}

#[test]
fn an_answer_without_changes_is_for_a_person() {
    let pretend = Pretend::new("nginx:1", &[said("{\"cause\": \"Buy a licence\"}")]);
    assert_eq!(pretend.run(), ended(State::Skipped, "byHand"));
    let book = pretend.book().borrow();
    assert_eq!(
        book.last(Kind::App, "wiki").unwrap().cause(),
        "Buy a licence"
    );
}

#[test]
fn the_box_tries_the_same_settings_once() {
    let pretend = Pretend::new("nginx:1", &[said("{\"cause\": \"x\"}")]);
    let service = pretend.service(Kind::App, "wiki").unwrap();
    assert!(pretend.book().borrow().is_due(&service, 1000));
    pretend.run();
    assert!(!pretend.book().borrow().is_due(&service, 900_000));
}
