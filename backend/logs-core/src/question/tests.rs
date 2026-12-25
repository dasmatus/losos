use super::*;

#[test]
fn a_header_adds_no_other_and_an_empty_one_is_left_out() {
    let request = Question::get(
        "/api/me",
        &[
            ("Remote-User", "matus\r\nX-Losos-As: root".into()),
            ("Remote-Groups", "\r\n".into()),
        ],
    );
    assert_eq!(
        request,
        "GET /api/me HTTP/1.0\r\nHost: 127.0.0.1\r\nAccept: application/json\r\n\
         Remote-User: matusX-Losos-As: root\r\n\r\n"
    );
}
