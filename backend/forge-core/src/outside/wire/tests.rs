use super::{Answer, Ask};

#[test]
fn a_question_and_an_answer_go_over_a_line() {
    let ask = Ask::Picture {
        url: "https://example.org/a.png".into(),
    };
    assert_eq!(Ask::read(&ask.line()), Some(ask));
    assert_eq!(Ask::read("{\"ask\":\"shell\"}"), None);

    let answer = Answer::of(200, b"a\nb".to_vec());
    let mut raw = answer.head().into_bytes();
    raw.push(b'\n');
    raw.extend_from_slice(answer.body());
    assert_eq!(Answer::read(&raw), Some(answer));
    assert_eq!(Answer::read(b"no line"), None);
}
