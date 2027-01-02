use super::Approval;
use crate::counting_random::CountingRandom;
use crate::token::Token;

#[test]
fn an_approval_holds_for_its_box_person_and_ask_only() {
    let random = CountingRandom::default();
    let ask = Token::fresh(&random).unwrap();
    let other = Token::parse(&"A".repeat(43)).unwrap();
    let signed = Approval::sign("the box's secret\n", &ask, "eva").unwrap();
    assert_eq!(signed.len(), 64);
    assert!(Approval::holds("the box's secret", &ask, "eva", &signed));
    assert!(!Approval::holds("another box's", &ask, "eva", &signed));
    assert!(!Approval::holds("the box's secret", &ask, "adam", &signed));
    assert!(!Approval::holds("the box's secret", &other, "eva", &signed));
    assert!(!Approval::holds(
        "the box's secret",
        &ask,
        "eva",
        &signed[..63]
    ));
}

#[test]
fn without_a_secret_nothing_is_signed_or_believed() {
    let ask = Token::parse(&"A".repeat(43)).unwrap();
    assert!(Approval::sign(" \n", &ask, "eva").is_none());
    assert!(!Approval::holds("", &ask, "eva", ""));
}
