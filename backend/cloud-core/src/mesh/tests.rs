use super::*;
use crate::collab::{Perm, Unopenable};
use alloc::string::ToString;
use alloc::vec;
use serde_json::json;

#[test]
fn document_frames_round_trip() {
    let message = DocFrame {
        name: "abc/12",
        payload: &[1, 2, 3],
    };
    assert_eq!(DocFrame::decode(&message.encode()), Some(message));
    assert_eq!(DocFrame::decode(&[5, b'a']), None);
    assert_eq!(DocFrame::decode(&[]), None);
}

#[test]
fn a_documents_name_says_its_share() {
    assert!(DocFrame::is_of(&DocFrame::name_of("abc", 12), "abc"));
    assert!(!DocFrame::is_of("abcd/12", "abc"));
}

#[test]
fn addresses() {
    assert_eq!(
        Address::split("bob@boxb.example"),
        Some(("bob", "boxb.example"))
    );
    assert_eq!(Address::split("a.b@x@boxb"), None);
    assert_eq!(Address::split("bob@BoxB"), None);
    assert_eq!(Address::split("bob@boxb:443"), None);
    assert_eq!(Address::split("bob@boxb/path"), None);
    assert_eq!(Address::split("@boxb"), None);
    assert_eq!(Address::split("bob@"), None);
}

#[test]
fn a_hello_is_taken_from_a_box_that_dialled_this_one() {
    let hello = |from: &str, to: &str| {
        let text = json!({"t": "hello", "v": 1, "from": from, "to": to, "key": "k", "nonce": "n"});
        Handshake::read(&Frame::Text(text.to_string())).unwrap()
    };
    let refused = |message: Handshake| message.into_hello("boxb").unwrap_err().reason;
    assert_eq!(
        hello("boxa", "boxb").into_hello("boxb").unwrap().from,
        "boxa"
    );
    assert_eq!(refused(hello("boxa", "boxc")), "wrong-box");
    assert_eq!(refused(hello("Box A", "boxb")), "bad-name");
    assert_eq!(refused(hello("boxb", "boxb")), "bad-name");
    assert_eq!(refused(Handshake::Ready), "protocol");
    assert!(Handshake::read(&Frame::Binary(vec![1])).is_err());
}

#[test]
fn a_known_boxs_key_must_be_the_one_kept() {
    assert!(!Refusal::check_pin(None, "boxa", "k").unwrap());
    assert!(Refusal::check_pin(Some("k"), "boxa", "k").unwrap());
    let changed = Refusal::check_pin(Some("old"), "boxa", "k").unwrap_err();
    assert_eq!(changed.reason, "key-changed");
    let other = Refusal::check_learned(Ok("old".into()), "k").unwrap_err();
    assert_eq!(other.reason, "not-that-box");
}

#[test]
fn only_a_code_crosses_for_an_error() {
    let packet = Packet::answer(4, Err(MeshError::Open(Unopenable::NotText)));
    let Ok(Frame::Text(text)) = packet.frame() else {
        panic!("a packet is text")
    };
    assert_eq!(text, r#"{"t":"res","id":4,"err":"not-text"}"#);
    assert_eq!(Packet::outcome(None, None), Ok(json!(null)));
    let gone = MeshError::Open(Unopenable::Unreadable);
    assert_eq!((gone.code(), gone.status()), ("not-found", 422));
    assert_eq!(
        MeshError::KeyChanged("boxa".into()).api_code(),
        "keyChanged"
    );
}

#[test]
fn a_box_offers_its_own_peoples_files_to_this_box() {
    let offer = |share, owner, recipient| {
        let offer = Offer {
            share,
            owner,
            recipient,
        };
        offer.login("boxb", "boxa").map_err(|e| e.code())
    };
    assert_eq!(offer("abc", "alice@boxa", "bob@boxb"), Ok("bob"));
    assert_eq!(offer("abc", "boss@bank", "bob@boxb"), Err("forbidden"));
    assert_eq!(offer("abc", "alice@boxa", "bob@boxc"), Err("forbidden"));
    assert_eq!(offer("../x", "alice@boxa", "bob@boxb"), Err("forbidden"));
    assert_eq!(offer("abc", "alice@boxa", "bob"), Err("bad-address"));
    assert!(Offer::too_many(500) && !Offer::too_many(499));
    assert_eq!(
        Sent::remote("bob@boxb", "boxa", Perm::Read).unwrap(),
        "boxb"
    );
    assert!(Sent::remote("bob@boxa", "boxa", Perm::Read).is_err());
    assert!(Sent::remote("bob@boxb", "boxa", Perm::None).is_err());
}

#[test]
fn a_folder_covers_what_is_below_it() {
    let parent = |file| match file {
        3 => Some(2),
        2 => Some(1),
        9 => Some(9),
        _ => None,
    };
    let tree = |root, folder| Tree { root, folder };
    assert!(tree(1, true).holds(3, parent));
    assert!(!tree(1, false).holds(3, parent));
    assert!(tree(3, false).holds(3, parent));
    assert!(!tree(3, true).holds(2, parent));
    assert!(!tree(1, true).holds(9, parent), "a loop ends");
}

#[test]
fn early_messages_wait_only_for_a_document_that_is_expected() {
    let mut early = Early::default();
    let message = |payload| DocFrame {
        name: "abc/1",
        payload,
    };
    early.hold(message(&[1]));
    early.expect("abc/1");
    for _ in 0..70 {
        early.hold(message(&[2]));
    }
    assert_eq!(early.take("abc/1"), vec![vec![2]; 64]);
    assert_eq!(early.take("abc/1").len(), 0);
}

#[test]
fn another_sites_page_is_told_apart_by_its_origin() {
    assert!(!Caller::is_foreign(None, "box.local"));
    assert!(!Caller::is_foreign(Some("https://Box.local/"), "box.local"));
    assert!(Caller::is_foreign(
        Some("https://evil.example"),
        "box.local"
    ));
    assert!(Caller::is_foreign(Some("null"), "null"));
    assert_eq!(Caller::display_name("  ", "bob"), "bob");
    assert_eq!(Caller::download_name("a\"b/č (1).md"), "a_b__ (1).md");
}

#[test]
fn a_hello_reads_the_same_on_the_wire() {
    let hello = Handshake::Hello {
        version: 1,
        from: "boxa".into(),
        to: "boxb".into(),
        key: "k".into(),
        nonce: "n".into(),
    };
    let wire = r#"{"t":"hello","v":1,"from":"boxa","to":"boxb","key":"k","nonce":"n"}"#;
    assert_eq!(hello.frame().unwrap(), Frame::Text(wire.into()));
}
