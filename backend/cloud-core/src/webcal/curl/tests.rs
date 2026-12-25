use super::*;

#[test]
fn a_read_comes_back_with_its_status_and_validators() {
    let out = b"BEGIN:VCALENDAR\n<<losos-webcal>>200\t\"v1\"\tWed, 21 Oct 2026 07:28:00 GMT";
    let answer = Curl::answer(0, out, "");
    assert_eq!(answer.status(), 200);
    assert_eq!(*answer.etag(), "\"v1\"");
    assert_eq!(*answer.last_modified(), "Wed, 21 Oct 2026 07:28:00 GMT");
    assert_eq!(*answer.body(), b"BEGIN:VCALENDAR");
    assert_eq!(*answer.error(), "");
}

#[test]
fn a_failure_is_said_in_words_and_has_no_body() {
    let answer = Curl::answer(6, b"half\n<<losos-webcal>>000\t\t", "curl: (6) x");
    assert_eq!(*answer.error(), "the server's name was not found");
    assert_eq!(*answer.body(), [] as [u8; 0]);
    assert_eq!(
        *Curl::answer(56, b"", "curl: (56) Recv failure").error(),
        "Recv failure"
    );
    assert_eq!(
        *Curl::answer(56, b"", "").error(),
        "the calendar could not be read (curl 56)"
    );
    assert!(Curl::may_try_next(7));
    assert!(!Curl::may_try_next(28));
}

#[test]
fn a_validator_with_a_line_break_is_left_out() {
    let request = Request::default()
        .with_etag("a\r\nX: y".into())
        .with_last_modified("Wed".into());
    let arguments = Curl::arguments(&request, "https://f.example/");
    assert!(!arguments.iter().any(|one| one.starts_with("If-None")));
    assert_eq!(
        arguments[arguments.len() - 4..],
        [
            "--header",
            "If-Modified-Since: Wed",
            "--",
            "https://f.example/"
        ]
    );
}
