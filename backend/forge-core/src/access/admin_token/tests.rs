use super::AdminToken;
use alloc::format;

#[test]
fn only_a_token_shaped_secret_is_read() {
    let made = "0a".repeat(20);
    assert_eq!(AdminToken::read(&format!("{made}\n")), Some(&*made));
    let written = "an_operators-own.token_of_32_abc";
    assert_eq!(written.len(), 32);
    assert_eq!(AdminToken::read(written), Some(written));
    assert_eq!(AdminToken::read(&written[1..]), None);
    for junk in [
        "",
        "a short one",
        "line one\nline two\nanother line",
        "[server]\npassword = 0123456789012345678901234567890123456789",
    ] {
        assert_eq!(AdminToken::read(junk), None, "{junk:?}");
    }
}
