use super::Reply;
use alloc::string::ToString as _;

#[test]
fn a_refusal_says_the_daemons_message_or_all_of_its_answer() {
    let said = |raw: &[u8]| Reply::read(500, raw).ok("GET", "/info").unwrap_err();
    let message = said(br#"{"message":"no"}"#);
    assert_eq!(message.to_string(), "GET /info: 500: no");
    assert_eq!(said(b"").to_string(), "GET /info: 500: null");
    assert_eq!(said(b"gone").to_string(), r#"GET /info: 500: "gone""#);
}
