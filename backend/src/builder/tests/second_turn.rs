use super::*;

#[test]
fn a_second_turn_shows_the_model_its_answer_and_what_is_wrong() {
    let config = Config {
        url: "http://127.0.0.1:11434".into(),
        model: DEFAULT_MODEL.into(),
        context: DEFAULT_CONTEXT,
        try_wait: Duration::from_secs(1),
    };
    let r = parse_request(&req("a clock")).unwrap();
    let repair = Repair {
        answer: "x".repeat(MAX_REPAIR_CHARS + 50),
        note: repair_note(Kind::Widget, &["one".into()], "a clock"),
    };
    let body = chat_body(&config, &r, Some(&repair));
    let messages = body["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 10);
    assert_eq!(messages[8]["role"], "assistant");
    assert_eq!(
        messages[8]["content"].as_str().unwrap().len(),
        MAX_REPAIR_CHARS
    );
    assert_eq!(
            messages[9]["content"],
            "Your widget has these mistakes:\n- one\nSend the whole widget again with them fixed, in the same shape: one ```html code block, then the Summary: line. It is still the widget for: a clock"
        );
    assert!(repair_note(Kind::App, &["two".into()], " a list\n").ends_with("one ```jsx code block, then the Name: and Summary: lines. It is still the app for: a list"));
    assert!(loop_note(Kind::App).contains(".map"));
}
