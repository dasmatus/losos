use super::*;

#[test]
fn a_librarys_error_is_a_failure_of_the_store() {
    let cause = "x".parse::<i64>().unwrap_err();
    let text = cause.to_string();
    assert_eq!(Error::from(cause), Error::Store(text.clone()));
    assert_eq!(Error::Store(text.clone()).to_string(), text);
    assert_eq!(Error::NotFound.to_string(), "not found");
    assert_eq!(Error::Forbidden.to_string(), "not allowed");
}
