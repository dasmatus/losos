use super::*;

#[test]
fn an_answer_reads_back_as_it_was_written() {
    let answer = Answer {
        status: 200,
        etag: "\"v1\"".into(),
        body: b"BEGIN:VCALENDAR\nEND:VCALENDAR".to_vec(),
        ..Answer::default()
    };
    let mut raw = answer.head().into_bytes();
    raw.push(b'\n');
    raw.extend_from_slice(&answer.body);
    assert_eq!(Answer::read(&raw), Some(answer));
    assert_eq!(Answer::read(b"nonsense\nx"), None);
    assert_eq!(Answer::read(b"{}"), Some(Answer::default()));
}

#[test]
fn a_request_is_one_line() {
    let request = Request {
        url: "webcal://f.example/a.ics".into(),
        ..Request::default()
    };
    let line = request.line();
    assert_eq!(line.matches('\n').count(), 1);
    assert_eq!(Request::read(&line), Some(request));
    assert_eq!(Request::read("hello"), None);
}
