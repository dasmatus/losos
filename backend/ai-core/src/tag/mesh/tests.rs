use super::*;

#[test]
fn a_long_answer_is_cut_to_a_turns_length() {
    let most = Limit::AnswerChars.count();
    let text = "é".repeat(most + 5);
    let answer = json!({ "choices": [{ "message": { "content": text } }] });
    let read = MeshHead::read(answer.to_string().as_bytes()).unwrap();
    assert_eq!(read.chars().count(), most);
    assert!(MeshHead::read(b"{}").unwrap_err().contains("nothing"));
    assert!(MeshHead::read(b"<html>").unwrap_err().contains("not JSON"));
}

#[test]
fn the_question_goes_to_the_chat_endpoint() {
    let head = MeshHead {
        url: "http://head:8080/v1/",
        model: "m",
    };
    assert_eq!(head.address(), "http://head:8080/v1/chat/completions");
    let question = head.question("which?");
    assert_eq!(question["messages"][1]["content"], "which?");
    assert!(question["messages"][0]["content"]
        .as_str()
        .unwrap()
        .ends_with(Writing::rule()));
}
