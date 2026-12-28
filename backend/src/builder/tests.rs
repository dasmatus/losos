use super::*;
use losos_ai_core::builder::Mistakes;
use serde_json::json;

#[test]
fn every_worked_example_is_an_answer_the_box_would_take() {
    for kind in [Kind::Widget, Kind::App] {
        let messages = kind.messages();
        let examples: Vec<&Value> = messages
            .iter()
            .filter(|m| m["role"] == "assistant")
            .collect();
        assert_eq!(examples.len(), 3, "{kind:?}");
        for example in examples {
            let text = example["content"].as_str().unwrap();
            let answer = Answer::parse(text, kind, crate::user_apps::Limit::NameChars.size());
            assert!(answer.summary().is_some(), "{kind:?}: {answer:?}");
            match kind {
                Kind::Widget => {
                    let files = answer.widget().unwrap();
                    assert_eq!(Mistakes::of(&files), Vec::<String>::new());
                }
                Kind::App => {
                    assert!(answer.name().is_some());
                    let checked = crate::jsx::check(answer.app().unwrap().content());
                    assert!(checked.ok(), "{:?}", checked.problems());
                }
            }
        }
        for user in messages.iter().filter(|m| m["role"] == "user") {
            assert!(
                user["content"].as_str().unwrap().ends_with("in English."),
                "{user}"
            );
        }
    }
}

#[test]
fn a_box_without_the_builder_says_so() {
    let b = Builder::new(None);
    assert_eq!(b.view(), json!({ "available": false, "reason": "off" }));
    let r = Request::parse(&json!({ "prompt": "a clock" })).unwrap();
    assert_eq!(b.start(r).unwrap_err().status(), 409);
    assert_eq!(b.stop("b1-1").unwrap_err().status(), 404);
}
