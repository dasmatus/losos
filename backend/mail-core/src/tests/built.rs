//! Messages the box builds itself: PGP, encoded words, import, Autocrypt.

use crate::{Address, Draft, Encoded, Envelope, PgpBody, Prepared, Submission, Written};
use serde_json::json;
use std::{
    format,
    string::{String, ToString},
    vec,
};

#[test]
fn a_pgp_body_is_armour_or_a_7bit_part_and_nothing_else() {
    let armored = "-----BEGIN PGP MESSAGE-----\n\nwV4D\n-----END PGP MESSAGE-----\n";
    let body = PgpBody::parse(&json!({ "mime": "encrypted", "armored": armored })).unwrap();
    assert_eq!(
        body,
        PgpBody::Encrypted {
            armored: "-----BEGIN PGP MESSAGE-----\r\n\r\nwV4D\r\n-----END PGP MESSAGE-----".into()
        }
    );
    // Anything after the armour could be a header or a part of its own.
    for bad in [
        "-----BEGIN PGP MESSAGE-----\nx\n-----END PGP MESSAGE-----\n--b\nContent-Type: text/html",
        "hello",
        "-----BEGIN PGP MESSAGE-----\nž\n-----END PGP MESSAGE-----",
    ] {
        assert!(
            PgpBody::parse(&json!({ "mime": "encrypted", "armored": bad })).is_err(),
            "{bad}"
        );
    }
    let sig = "-----BEGIN PGP SIGNATURE-----\n\niHUE\n-----END PGP SIGNATURE-----";
    let part = "Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nAhoj=\r\n";
    let body =
        PgpBody::parse(&json!({ "mime": "signed", "part": part, "signature": sig })).unwrap();
    assert!(matches!(&body, PgpBody::Signed { part: p, .. } if p == part));
    // A signed part is kept byte for byte, so it must already be CRLF.
    let lf = part.replace("\r\n", "\n");
    assert!(PgpBody::parse(&json!({ "mime": "signed", "part": lf, "signature": sig })).is_err());
    assert!(PgpBody::parse(
        &json!({ "mime": "signed", "part": "hello\r\n\r\n", "signature": sig })
    )
    .is_err());
    assert!(PgpBody::parse(&json!({ "mime": "other" })).is_err());
    let draft = Draft::parse(&json!({ "to": "eva@x.org", "text": "", "pgp": { "mime": "encrypted", "armored": armored } })).unwrap();
    assert!(draft.pgp().is_some());
    assert!(Draft::parse(&json!({ "to": "eva@x.org", "text": "" }))
        .unwrap()
        .pgp()
        .is_none());
}

#[test]
fn names_and_subjects_outside_ascii_are_encoded_words() {
    assert_eq!(Encoded::words("Plan"), "Plan");
    let e = Encoded::words("Plán na štvrtok");
    assert!(e.starts_with("=?UTF-8?B?") && e.ends_with("?="), "{e}");
    let long = Encoded::words(&"ľ".repeat(80));
    assert!(long.split("\r\n ").all(|w| w.len() <= 75), "{long}");
    assert_eq!(
        Address::mailbox(Some("Eva"), "eva@x.org"),
        "Eva <eva@x.org>"
    );
    assert_eq!(
        Address::mailbox(Some("Eva, M."), "eva@x.org"),
        "\"Eva, M.\" <eva@x.org>"
    );
    assert_eq!(Address::mailbox(None, "eva@x.org"), "eva@x.org");
    assert!(Address::mailbox(Some("Éva"), "eva@x.org").starts_with("=?UTF-8?B?"));
}

#[test]
fn an_encrypted_message_is_rfc_3156_with_the_armour_untouched() {
    let from = Address::new(Some("Matúš".into()), "matus@mattbox.home.arpa".into());
    let to = vec!["eva@mattbox.home.arpa".to_string()];
    let answers = ["m1@x".to_string()];
    let thread = ["m0@x".to_string(), "m1@x".to_string()];
    let env = Envelope::build()
        .from(&from)
        .to(&to)
        .cc(&[])
        .subject("Plan")
        .date("Thu, 22 Oct 2026 10:00:00 +0000")
        .message_id("<abc@mattbox.home.arpa>")
        .in_reply_to(&answers)
        .references(&thread)
        .autocrypt(Some(
            " addr=matus@mattbox.home.arpa; prefer-encrypt=mutual; keydata=\r\n AAAA",
        ))
        .done();
    let armored = "-----BEGIN PGP MESSAGE-----\r\n\r\nwV4D\r\n-----END PGP MESSAGE-----";
    let raw = String::from_utf8(env.to_bytes(
        &PgpBody::Encrypted {
            armored: armored.into(),
        },
        "B1",
    ))
    .unwrap();
    assert!(raw.contains("\r\nTo: eva@mattbox.home.arpa\r\n"));
    assert!(raw.contains("In-Reply-To: <m1@x>\r\nReferences: <m0@x> <m1@x>\r\n"));
    assert!(raw.contains(
        "Autocrypt: addr=matus@mattbox.home.arpa; prefer-encrypt=mutual; keydata=\r\n AAAA\r\n"
    ));
    assert!(raw.contains("Content-Type: multipart/encrypted;\r\n protocol=\"application/pgp-encrypted\";\r\n boundary=\"B1\""));
    assert!(raw.contains("--B1\r\nContent-Type: application/pgp-encrypted\r\n"));
    assert!(raw.contains("Version: 1\r\n"));
    assert!(raw.contains(&format!("\r\n\r\n{armored}\r\n\r\n--B1--\r\n")));
    assert!(raw.lines().all(|l| l.len() <= 998));
    assert!(!raw.replace("\r\n", "").contains('\n'), "bare LF");

    let part = "Content-Type: text/plain; charset=utf-8\r\n\r\nAhoj";
    let raw = String::from_utf8(env.to_bytes(
        &PgpBody::Signed {
            part: part.into(),
            signature: "SIG".into(),
            micalg: "pgp-sha256",
        },
        "B2",
    ))
    .unwrap();
    assert!(raw.contains("multipart/signed; micalg=pgp-sha256;"));
    // Exactly the bytes signed, between the delimiter and the next one.
    assert!(raw.contains(&format!(
        "--B2\r\n{part}\r\n--B2\r\nContent-Type: application/pgp-signature"
    )));
}

#[test]
fn an_imported_message_is_submitted_and_moved_to_sent() {
    let prep = Prepared::build()
        .identity(Some("i7".into()))
        .drafts("d".into())
        .sent("s".into())
        .message_id(vec![])
        .references(vec![])
        .done();
    let calls = Submission::import_calls("c", "blob1", "d");
    assert_eq!(calls[0][1]["emails"]["m"]["blobId"], "blob1");
    assert_eq!(
        calls[0][1]["emails"]["m"]["mailboxIds"],
        json!({ "d": true })
    );
    let resp = json!({ "methodResponses": [["Email/import", { "created": { "m": { "id": "e9" } } }, "e"]] });
    assert_eq!(Submission::imported(&resp).unwrap(), "e9");
    let resp = json!({ "methodResponses": [["Email/import", { "notCreated": { "m": { "type": "invalidEmail" } } }, "e"]] });
    assert_eq!(Submission::imported(&resp).unwrap_err().status(), 422);
    let calls = Submission::calls("c", "i7", "e9", &prep);
    assert_eq!(calls[0][1]["create"]["send"]["emailId"], "e9");
    assert_eq!(
        calls[0][1]["onSuccessUpdateEmail"]["#send"]["mailboxIds/s"],
        true
    );
}

#[test]
fn a_plain_message_carries_the_autocrypt_header() {
    let prep = Prepared::build()
        .identity(Some("i7".into()))
        .drafts("d".into())
        .sent("s".into())
        .message_id(vec![])
        .references(vec![])
        .done();
    let from = Address::new(None, "matus@mattbox.home.arpa".into());
    let draft = Draft::parse(&json!({ "to": "eva@mattbox.home.arpa", "text": "hi" })).unwrap();
    let written = Written::build()
        .from(&from)
        .draft(&draft)
        .autocrypt(Some(" addr=x"))
        .done();
    let calls = written.calls("c", &prep);
    assert_eq!(
        calls[0][1]["create"]["draft"]["header:Autocrypt:asRaw"],
        " addr=x"
    );
}
