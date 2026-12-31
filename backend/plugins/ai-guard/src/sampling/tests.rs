use super::{Budget, Mode, Writing};

#[test]
fn thinking_reasons_within_a_bound_and_plain_does_not_reason() {
    let body = Mode::Thinking.chat("qwen3.5:0.8b", 12288, 700, "sys", "user");
    assert_eq!(body["think"], true);
    assert_eq!(body["stream"], true);
    assert_eq!(
        body["options"]["num_predict"],
        700 + Budget::Thinking.tokens()
    );
    assert_eq!(body["options"]["presence_penalty"], 1.5);
    assert_eq!(body["options"]["top_k"], 20);
    assert_eq!(body["messages"][0]["content"], Writing::with("sys"));
    assert!(body["options"]["stop"]
        .as_array()
        .is_some_and(|stops| !stops.is_empty()));
    let plain = Mode::Plain.chat("qwen3.5:0.8b", 12288, 700, "sys", "user");
    assert_eq!(plain["think"], false);
    assert_eq!(plain["options"]["num_predict"], 700);
    assert_eq!(plain["messages"][1]["content"], "user");
}
