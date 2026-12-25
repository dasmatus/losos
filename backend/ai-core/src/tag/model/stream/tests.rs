use super::*;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::cell::RefCell;

#[test]
fn a_stream_becomes_one_reply() {
    let said = RefCell::new(Vec::new());
    let say = |step: &str| said.borrow_mut().push(step.to_string());
    let mut stream = ModelStream::default();
    for line in [
        ": a comment",
        "data:",
        "data: noise",
        r#"data: {"choices":[]}"#,
        r#"data: {"choices":[{"delta":{"reasoning":"hm","content":""}}]}"#,
        r#"data: {"choices":[{"delta":{"reasoning_content":"m"}}]}"#,
        r#"data: {"choices":[{"delta":{"content":"at"}}]}"#,
        r#"data: {"choices":[{"delta":{"content":" noon","tool_calls":[{"id":"a"}]}}]}"#,
    ] {
        assert_eq!(stream.take(line, &say), Ok(Progress::More), "{line}");
    }
    assert_eq!(stream.take("data: [DONE]", &say), Ok(Progress::Ended));
    let reply = stream.reply();
    assert_eq!((&**reply.thinking(), &**reply.answer()), ("hmm", "at noon"));
    assert_eq!(*reply.tool_calls()[0].id(), "a");
    assert_eq!(
        *said.borrow(),
        ["is thinking through it", "is writing", "is writing"]
    );
}

#[test]
fn a_failure_and_too_many_tools_end_the_request() {
    let mut stream = ModelStream::default();
    let failed = stream.take(r#"data: {"error":"no memory"}"#, &|_| {});
    assert_eq!(failed, Err("the box's model failed: \"no memory\"".into()));
    let many = r#"data: {"choices":[{"delta":{"tool_calls":[{"index":1000000}]}}]}"#;
    let refused = stream.take(many, &|_| {}).unwrap_err();
    assert!(refused.contains("too many tools"), "{refused}");
}
