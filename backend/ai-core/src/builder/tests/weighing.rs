//! Which answer is kept, and what goes back to the model.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::Given;
use crate::builder::{Attempt, Best, Compiled, Fault, Kind, Request, Streamed};

/// Answers of a build of an app.
struct Tried;

impl Tried {
    fn request() -> Request {
        let mut doc = Given::prompt("a shopping list");
        doc["kind"] = "app".into();
        Request::parse(&doc).unwrap()
    }

    fn app(code: Option<&str>, problems: &[&str]) -> Attempt {
        let answer = Given::streamed("```jsx\nfunction App() {}\n```\nName: List");
        Attempt::judge(Kind::App, answer, Given::name_chars(), |source| {
            assert_eq!(source, "function App() {}");
            Compiled {
                code: code.map(Into::into),
                problems: problems.iter().map(|text| (*text).into()).collect(),
            }
        })
    }

    fn nothing() -> Attempt {
        let answer = Given::streamed("Sorry.");
        Attempt::judge(Kind::App, answer, Given::name_chars(), |_| {
            panic!("there is no app to compile")
        })
    }
}

#[test]
fn an_app_that_passes_the_check_is_tried_and_one_that_does_not_is_not() {
    let req = Tried::request();
    let clean = Tried::app(Some("ok()"), &[]);
    let findings = clean.findings(&req);
    assert_eq!(findings, Vec::<String>::new());
    assert_eq!(clean.to_try(&findings), Some("ok()"));

    let wrong = Tried::app(Some("ok()"), &["no DataGrid"]);
    let findings = wrong.findings(&req);
    assert_eq!(findings, ["no DataGrid"]);
    assert_eq!(wrong.to_try(&findings), None);

    let nothing = Tried::nothing();
    assert_eq!(nothing.made, Err(Fault::NoApp));
    assert!(nothing.findings(&req)[0].contains("no ```jsx code block"));
}

#[test]
fn an_example_sent_back_is_a_finding() {
    let turns = Kind::App.messages();
    let disk = turns.last().unwrap()["content"].as_str().unwrap();
    let attempt = Attempt::judge(
        Kind::App,
        Given::streamed(disk),
        Given::name_chars(),
        |_| Compiled {
            code: Some("ok()".into()),
            problems: vec![],
        },
    );
    let findings = attempt.findings(&Tried::request());
    assert_eq!(
        findings,
        ["This is the example from the instructions, the app for \"Show how full the disk is.\", not the app that was asked for. Write the app for what was asked."]
    );
}

#[test]
fn a_worse_answer_is_dropped_and_an_equal_one_takes_over() {
    let req = Tried::request();
    let mut best = Best::default();
    assert!(best.is_empty());
    let one = vec![String::from("one")];
    let repair = best.weigh(&req, 0, Tried::app(None, &["one"]), one.clone());
    assert!(repair.unwrap().note.contains("- one\n"));
    // It compiles, so it wins with more mistakes.
    let two = vec![String::from("one"), String::from("two")];
    best.weigh(&req, 1, Tried::app(Some("a()"), &[]), two.clone());
    // No app at all, whatever is said of it, loses.
    best.weigh(&req, 2, Tried::nothing(), one);
    // The last round asks for nothing more.
    let last = best.weigh(&req, 3, Tried::app(Some("b()"), &[]), two);
    assert_eq!(last, None);
    let kept = best.into_kept().unwrap();
    assert_eq!(kept.findings, ["one", "two"]);
    assert_eq!(kept.attempt.made.unwrap().code.as_deref(), Some("b()"));
}

#[test]
fn nothing_found_wrong_ends_the_loop_and_a_repeating_answer_goes_back() {
    let req = Tried::request();
    let mut best = Best::default();
    assert_eq!(
        best.weigh(&req, 0, Tried::app(Some("a()"), &[]), vec![]),
        None
    );
    let looped = Attempt::judge(
        Kind::App,
        Streamed {
            looped: true,
            ..Given::streamed("```jsx\na\na\n")
        },
        Given::name_chars(),
        |_| Compiled::default(),
    );
    assert_eq!(looped.findings(&req), Vec::<String>::new());
    assert_eq!(looped.to_try(&[]), None);
    let repair = best.weigh(&req, 0, looped, vec![]).unwrap();
    assert!(repair.note.starts_with("Your answer repeated"));
}
