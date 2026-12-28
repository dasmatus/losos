//! `old.json` holds rules as boxes kept them before the language, with what
//! the old checks made of a password.

use alloc::{string::String, vec, vec::Vec};

use serde_json::{json, Value};

use super::Ask;
use crate::{PasswordRules, Program, Setting};

#[derive(serde::Deserialize)]
struct Case {
    check: Value,
    password: String,
    name: String,
    now: u64,
    met: bool,
}

#[derive(serde::Deserialize)]
struct Save {
    rules: Value,
    example: String,
    refusal: Option<String>,
}

#[derive(serde::Deserialize)]
struct Shared {
    cases: Vec<Case>,
    saves: Vec<Save>,
}

impl Shared {
    fn read() -> Shared {
        serde_json::from_str(include_str!("old.json")).expect("the cases")
    }
}

fn converted(rules: &Value) -> PasswordRules {
    serde_json::from_value(json!({ "rules": rules })).expect("rules a box kept")
}

#[test]
fn a_converted_rule_answers_as_it_did() {
    for (line, case) in Shared::read().cases.into_iter().enumerate() {
        let rules = converted(&json!([{ "check": case.check }]));
        let program = Program::read(rules.script()).expect("a script");
        let setting = Setting::new(&case.name, case.now);
        let answer = program.judge(&case.password, setting).expect("an answer");
        assert_eq!(answer.len(), 1, "case {line}");
        assert_eq!(answer[0].kept(), case.met, "case {line}: {}", case.check);
    }
}

#[test]
fn converted_rules_are_saved_with_the_same_example() {
    for (line, save) in Shared::read().saves.into_iter().enumerate() {
        let answer = converted(&save.rules).validate(&save.example, Ask::eva());
        match (&answer, &save.refusal) {
            (Ok(()), None) => {}
            (Err(why), Some(part)) => assert!(why.contains(part), "save {line}: {why}"),
            _ => panic!("save {line}: {answer:?}"),
        }
    }
}

#[test]
fn sentences_words_and_patterns_come_across_whole() {
    let rules = converted(&json!([
        { "label": "Say \"fish\"", "check": { "kind": "contains", "any": ["a\"b\\c"], "times": 1 } },
        { "check": { "kind": "avoids", "any": ["long word"] } },
        { "check": { "kind": "avoids", "any": vec!["a much longer word"; 50] } },
        { "check": { "kind": "pattern", "regex": "\\d\"$" } },
    ]));
    let program = Program::read(rules.script()).expect("a script");
    let answer = program.judge("a\"b\\c 1\"", Ask::eva()).expect("an answer");
    let kept: Vec<bool> = answer.iter().map(crate::Outcome::kept).collect();
    assert_eq!(answer[0].says(), "Say \"fish\"");
    assert_eq!(kept, [true; 4]);
    assert_eq!(answer[2].says().chars().count(), 160);
}

#[test]
fn what_no_box_wrote_is_not_read_as_rules() {
    for bad in [
        r#"{"rules":[{"check":{"kind":"wordle"}}]}"#,
        r#"{"rules":[{"check":{"kind":"month","total":3}}]}"#,
        r#"{"rules":[{"check":{"kind":"digitSum"}}]}"#,
        r#"{"scripts":""}"#,
    ] {
        assert!(serde_json::from_str::<PasswordRules>(bad).is_err(), "{bad}");
    }
}
