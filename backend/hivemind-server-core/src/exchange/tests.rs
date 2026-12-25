use alloc::vec;

use losos_hivemind::hybrid::SignPublic;
use losos_hivemind::Error;

use super::{Card, Introduction};
use crate::pairing::Code;

#[test]
fn a_box_is_pinned_only_as_it_proved_itself() {
    let public = SignPublic {
        ecdsa: vec![1; 5],
        mldsa: vec![2; 9],
    };
    let card = Card {
        name: "a.local",
        url: "ws://a.local:2334",
        public: &public,
    };
    let code = Code::from_random(&[7; 13]);
    let sent = card.typed(&code);
    let bytes = sent.encode();
    assert_eq!(Introduction::decode(&bytes), Ok(sent.clone()));
    assert!(Introduction::decode(&bytes[..bytes.len() - 1]).is_err());

    let pinned = sent.clone().accept(&code, false).expect("proved");
    assert_eq!((&*pinned.name, &*pinned.url), (card.name, card.url));
    assert_eq!(sent.clone().accept(&code, true), Err(Error::WrongId));
    assert!(card.shown(&code).accept(&code, true).is_ok());
    let moved = Introduction {
        url: "ws://evil.local:2334".into(),
        ..sent
    };
    assert_eq!(moved.accept(&code, false), Err(Error::WrongId));
}
