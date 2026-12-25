use super::*;

fn presence(client: u64, clock: u32, json: &str) -> Vec<u8> {
    let mut clients = HashMap::new();
    clients.insert(
        ClientID::new(client),
        AwarenessUpdateEntry {
            clock,
            json: json.into(),
        },
    );
    Message::Awareness(AwarenessUpdate { clients }).encode_v1()
}

fn drain(rx: &mut mpsc::Receiver<Vec<u8>>) -> Vec<Message> {
    let mut out = Vec::new();
    while let Ok(m) = rx.try_recv() {
        out.extend(decode_all(&m).unwrap());
    }
    out
}

#[test]
fn a_cursor_belongs_to_the_peer_that_sent_it() {
    let a = Room::new();
    let (p1, mut rx1) = a.join(Access::Write);
    let (p2, mut rx2) = a.join(Access::Read);
    drain(&mut rx1);
    drain(&mut rx2);
    a.receive(p1, &presence(7, 1, r#"{"user":{"name":"alice"}}"#))
        .unwrap();
    // Read-only peers see cursors too.
    assert!(matches!(drain(&mut rx2)[..], [Message::Awareness(_)]));
    // Peer 2 tries to move and then remove alice's cursor.
    a.receive(p2, &presence(7, 5, r#"{"user":{"name":"mallory"}}"#))
        .unwrap();
    a.receive(p2, &presence(7, 6, "null")).unwrap();
    assert_eq!(drain(&mut rx1), [] as [yrs::sync::Message; 0]);
    // A newcomer still sees alice.
    let (_, mut rx3) = a.join(Access::Write);
    let got = drain(&mut rx3);
    let Message::Awareness(u) = &got[1] else {
        panic!("{got:?}")
    };
    assert!(u.clients[&ClientID::new(7)].json.contains("alice"));
    // When alice's connection goes, her cursor goes for everyone.
    a.leave(p1);
    let got = drain(&mut rx2);
    let Message::Awareness(u) = &got[0] else {
        panic!("{got:?}")
    };
    assert_eq!(&*u.clients[&ClientID::new(7)].json, "null");
}

#[test]
fn oversized_and_malformed_messages_are_refused() {
    let a = Room::new();
    let (p, _rx) = a.join(Access::Write);
    assert_eq!(
        a.receive(p, &vec![0u8; MAX_MESSAGE + 1]),
        Err(Refused::TooLarge)
    );
    assert_eq!(a.receive(p, &[0, 9, 9, 9]), Err(Refused::Malformed));
    assert_eq!(a.receive(p, &[]), Err(Refused::Malformed));
    // An update that would push the text past its limit.
    let big = Room::from_text(&"x".repeat(MAX_TEXT + 10));
    let update = Message::Sync(SyncMessage::Update(big.encode_state())).encode_v1();
    assert_eq!(a.receive(p, &update), Err(Refused::TextTooLarge));
    assert_eq!(a.text(), "");
}

#[test]
fn a_queue_that_fills_drops_its_peer() {
    let a = Room::new();
    let (_slow, _rx) = a.join(Access::Write);
    for i in 0..QUEUE + 5 {
        a.replace_text(&format!("{i}"));
    }
    assert_eq!(a.peers(), 0);
}

#[test]
fn an_outside_write_merges_with_what_was_typed_since() {
    let a = Room::from_text("title\n\nbody\n");
    let (base, _) = a.snapshot();
    // Someone types in the editor...
    a.replace_text("title\n\nbody, more\n");
    // ...while a sync app uploads a version made from the old file.
    let next = a.merge_external(&base, "New title\n\nbody\n").unwrap();
    assert_eq!(
        Room::from_state(&next).unwrap().text(),
        "New title\n\nbody\n"
    );
    assert_eq!(a.text(), "New title\n\nbody, more\n");
}
