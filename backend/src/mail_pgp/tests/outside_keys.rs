use super::*;

#[test]
fn outside_keys_come_from_contacts_autocrypt_wkd_then_the_keyserver() {
    let (keys, _, web, _) = store("find");
    let friend = key("Friend <friend@example.org>", None);
    let bin = friend.to_public_key().to_bytes().unwrap();
    let fp = format!("{:X}", friend.fingerprint());

    // Nothing anywhere: WKD (both methods), then the keyserver.
    assert!(keys
        .find("eva", "friend@example.org", Vec::new)
        .unwrap()
        .is_empty());
    let asked = web.1.lock().unwrap().clone();
    assert_eq!(asked.len(), 3, "{asked:?}");
    assert!(asked[0].starts_with("https://openpgpkey.example.org/"));
    assert!(asked[1].starts_with("https://example.org/"));
    assert_eq!(
        asked[2],
        "https://keys.example.net/vks/v1/by-email/friend%40example.org"
    );

    // The direct method answers.
    web.0.lock().unwrap().insert(asked[1].clone(), bin.clone());
    let found = keys.find("eva", "friend@example.org", Vec::new).unwrap();
    assert_eq!((found.len(), found[0].source()), (1, Source::Wkd));
    assert_eq!(*found[0].fingerprint(), fp);

    // A key WKD serves for some other address is not taken.
    let stranger = key("Stranger <x@example.org>", None);
    web.0.lock().unwrap().insert(
        asked[1].clone(),
        stranger.to_public_key().to_bytes().unwrap(),
    );
    assert!(keys
        .find("eva", "friend@example.org", Vec::new)
        .unwrap()
        .is_empty());

    // Autocrypt: learned from the sender's own mail, newer wins, and the
    // web is not asked once it is known.
    let header = Autocrypt::header("friend@example.org", &bin);
    keys.learn(
        "eva",
        "eva@mattbox.home.arpa",
        "Friend@example.org",
        "2026-10-22T08:00:00Z",
        &header,
    );
    web.1.lock().unwrap().clear();
    let found = keys.find("eva", "friend@example.org", Vec::new).unwrap();
    assert_eq!((found.len(), found[0].source()), (1, Source::Autocrypt));
    assert!(web.1.lock().unwrap().is_empty());
    // An older message does not replace it; a header for someone else
    // than the sender is ignored.
    let stranger_header = Autocrypt::header(
        "friend@example.org",
        &stranger.to_public_key().to_bytes().unwrap(),
    );
    keys.learn(
        "eva",
        "eva@mattbox.home.arpa",
        "friend@example.org",
        "2026-10-21T08:00:00Z",
        &stranger_header,
    );
    keys.learn(
        "eva",
        "eva@mattbox.home.arpa",
        "mallory@example.org",
        "2026-10-23T08:00:00Z",
        &stranger_header,
    );
    let found = keys.find("eva", "friend@example.org", Vec::new).unwrap();
    assert_eq!(*found[0].fingerprint(), fp);
    // Adam learned nothing.
    assert!(keys.peers("adam").is_empty());

    // A contact card's key comes first.
    let card_key = key("Friend <friend@example.org>", None);
    let card = format!(
        "BEGIN:VCARD\nEMAIL:friend@example.org\nKEY;ENCODING=b:{}\nEND:VCARD\n",
        base64::engine::general_purpose::STANDARD
            .encode(card_key.to_public_key().to_bytes().unwrap())
    );
    let found = keys
        .find("eva", "friend@example.org", || vec![card])
        .unwrap();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].source(), Source::Contacts);
    assert_eq!(found[1].source(), Source::Autocrypt);
}
