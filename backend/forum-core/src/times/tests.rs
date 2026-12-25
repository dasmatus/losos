use super::*;

#[test]
fn one_moment_in_three_shapes() {
    let at = 1_700_000_000;
    assert_eq!(Times::rfc3339(at), "2023-11-14T22:13:20Z");
    assert_eq!(Times::http_date(at), "Tue, 14 Nov 2023 22:13:20 GMT");
    assert_eq!(Times::page(at), "2023-11-14 22:13");
    assert_eq!(Times::page(i64::MAX), "1970-01-01 00:00");
}
