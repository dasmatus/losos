//! Finding, publishing and learning keys, with bytes for keys.

use super::super::keys::Found;
use std::format;
use std::string::{String, ToString};
use std::vec;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::json;

use crate::keys::{
    Autocrypt, KeyFacts, Keyserver, Matches, Peer, Peers, Percent, Person, PublicName, Source,
    Vcard, Wkd,
};

fn facts(fingerprint: &str, uid: &str) -> KeyFacts {
    KeyFacts::build()
        .fingerprint(fingerprint.into())
        .user_ids(vec![uid.into()])
        .created(1)
        .done()
}

#[test]
fn wkd_hashes_the_local_part_as_the_draft_does() {
    // The example in draft-koch-openpgp-webkey-service, section 3.1.
    assert_eq!(Wkd::hash("Joe.Doe"), "iy9q119eutrkn8s1mk4r39qejnbu3n5q");
    assert_eq!(Wkd::hash("joe.doe"), "iy9q119eutrkn8s1mk4r39qejnbu3n5q");
}

#[test]
fn only_names_on_the_internet_are_asked() {
    assert!(PublicName::is("example.org"));
    assert!(PublicName::is("mail.posteo.de"));
    for bad in [
        "localhost",
        "box.local",
        "mattbox.home.arpa",
        "10.0.0.1",
        "a..b",
        "-x.org",
        "evil.org/x",
        "noDot",
    ] {
        assert!(!PublicName::is(bad), "{bad}");
    }
    let urls = Wkd::urls("Joe.Doe@Example.org").unwrap();
    assert_eq!(
        urls[0],
        "https://openpgpkey.example.org/.well-known/openpgpkey/example.org/hu/iy9q119eutrkn8s1mk4r39qejnbu3n5q?l=Joe.Doe"
    );
    assert_eq!(
        urls[1],
        "https://example.org/.well-known/openpgpkey/hu/iy9q119eutrkn8s1mk4r39qejnbu3n5q?l=Joe.Doe"
    );
    assert!(Wkd::urls("eva@mattbox.local").is_none());
}

#[test]
fn a_keyserver_is_https_and_never_hears_of_this_network() {
    assert_eq!(Keyserver::at("http://keys.example.net"), None);
    let server = Keyserver::at("https://keys.example.net").unwrap();
    assert_eq!(
        server.by_email("friend@example.org").unwrap(),
        "https://keys.example.net/vks/v1/by-email/friend%40example.org"
    );
    assert_eq!(server.by_email("eva@box.local"), None);
}

#[test]
fn a_header_teaches_only_the_senders_own_key() {
    let header = Autocrypt::header("friend@example.org", &[7; 90]);
    assert!(header.lines().all(|l| l.len() <= 78), "{header}");
    let me = "eva@mattbox.home.arpa";
    let taught = Autocrypt::taught(&header, "Friend@example.org", me).unwrap();
    assert_eq!(*taught.addr(), "friend@example.org");
    assert_eq!(*taught.key(), [7; 90]);
    assert_eq!(Autocrypt::taught(&header, "mallory@example.org", me), None);
    let own = Autocrypt::header(me, &[7]);
    assert_eq!(Autocrypt::taught(&own, me, me), None);
    // An attribute Level 1 does not know makes the header unusable, unless
    // it starts with an underscore.
    assert!(Autocrypt::parse("addr=a@b.org; keydata=AAAA; future=1").is_none());
    assert!(Autocrypt::parse("addr=a@b.org; _x=1; keydata=AAAA").is_some());
    assert!(Autocrypt::parse("keydata=AAAA").is_none());
}

#[test]
fn a_newer_message_replaces_a_learned_key_and_an_older_one_does_not() {
    let mut peers = Peers::default();
    assert!(peers.takes("a@b.org", "2026-10-22T08:00:00Z"));
    let peer = Peer::build()
        .key("K".into())
        .fingerprint("F".into())
        .seen("2026-10-22T08:00:00Z".into())
        .done();
    peers.put("a@b.org", peer.clone());
    assert!(!peers.takes("a@b.org", "2026-10-22T08:00:00Z"));
    assert!(peers.takes("a@b.org", "2026-10-23T08:00:00Z"));
    assert_eq!(
        serde_json::to_value(&peers).unwrap(),
        json!({ "a@b.org": { "key": "K", "fingerprint": "F", "seen": "2026-10-22T08:00:00Z" } })
    );
    for i in 0..1999 {
        peers.put(&format!("p{i}@b.org"), peer.clone());
    }
    assert!(!peers.takes("new@b.org", "2026-10-23T08:00:00Z"));
    assert!(peers.takes("a@b.org", "2026-10-23T08:00:00Z"));
}

#[test]
fn a_card_hands_over_its_key_only_for_its_own_address() {
    let key = [1u8, 2, 3, 250, 251, 252];
    let b64 = STANDARD.encode(key);
    let v4 = Vcard::read(&format!(
        "BEGIN:VCARD\r\nEMAIL;TYPE=work:friend@example.org\r\nKEY:data:application/pgp-keys;base64,{}\r\n {}\r\nEND:VCARD\r\n",
        &b64[..4],
        &b64[4..]
    ));
    assert_eq!(v4.keys("Friend@Example.org"), [key]);
    assert_eq!(v4.keys("someone@example.org").len(), 0);
    let card = |line: &str| {
        Vcard::read(&format!(
            "BEGIN:VCARD\nitem1.EMAIL:mailto:a@b.org\n{line}\nEND:VCARD\n"
        ))
        .keys("a@b.org")
    };
    assert_eq!(card(&format!("KEY;TYPE=PGP;ENCODING=b:{b64}")), [key]);
    let armored = "-----BEGIN PGP PUBLIC KEY BLOCK-----\nx";
    assert_eq!(
        card(&format!("KEY:{}", armored.replace('\n', "\\n"))),
        [armored.as_bytes()]
    );
    assert_eq!(card("KEY:data:application/pgp-keys,a%20b\\nc"), [b"a b\nc"]);
    let elsewhere = card("KEY;MEDIATYPE=application/pgp-keys:https://example.org/k.asc");
    assert_eq!(elsewhere.len(), 0);
}

#[test]
fn an_escape_is_decoded_and_anything_else_stays() {
    assert_eq!(Percent::encode("é a@b"), "%C3%A9%20a%40b");
    assert_eq!(Percent::decode("%C3%A9%20a"), "é a");
    assert_eq!(Percent::decode("100% 5%é%zz%2"), "100% 5%é%zz%2");
    assert_eq!(Percent::decode("%aé"), "%aé");
}

#[test]
fn a_key_is_offered_once_and_only_for_its_address() {
    let mut matches = Matches::of("friend@example.org");
    let armored = || String::from("A");
    matches.add(Source::Wkd, &facts("1", "Else <x@example.org>"), armored);
    assert!(matches.is_empty());
    let friend = facts("2", "Friend <Friend@Example.org>");
    matches.add(Source::Contacts, &friend, armored);
    matches.add(Source::Autocrypt, &friend, armored);
    // Autocrypt's header already said whose key it is.
    matches.add(Source::Autocrypt, &facts("3", "no address"), armored);
    let found = matches.into_found();
    let sources: vec::Vec<_> = found.iter().map(Found::source).collect();
    assert_eq!(sources, [Source::Contacts, Source::Autocrypt]);
    assert_eq!(
        serde_json::to_value(&found[0]).unwrap(),
        json!({ "source": "contacts", "fingerprint": "2",
            "userIds": ["Friend <Friend@Example.org>"], "created": 1, "publicKey": "A" })
    );
}

#[test]
fn a_name_in_a_path_stays_inside_its_folder() {
    assert_eq!(
        Person::named("eva").unwrap().credential(),
        "mail-key-eva".to_string()
    );
    for bad in ["", "..", ".x", "a/b", "é"] {
        assert_eq!(Person::named(bad).unwrap_err().status(), 400, "{bad}");
    }
}
