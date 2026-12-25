use super::Chunk;

#[test]
fn reads_the_answer_the_reasoning_and_the_end() {
    let chunk = Chunk::parse(
        r#"{"message":{"role":"assistant","content":"","thinking":"Hm"},"done":false}"#,
    );
    assert_eq!(chunk.as_ref().map(|c| c.thinking.as_str()), Some("Hm"));
    let last = Chunk::parse(r#"{"message":{"content":"ok"},"done":true}"#).expect("a chunk");
    assert_eq!((last.text.as_str(), last.done), ("ok", true));
    assert_eq!(Chunk::parse("  "), None);
    assert!(Chunk::parse("nope").is_some_and(|c| c.error.is_some()));
}
