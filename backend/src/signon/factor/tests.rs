//! RFC 6238's own vectors, a used code refused, sealing, the rows and
//! what is held in memory.

use super::pending::{Pending, Purpose, Window};
use super::rows::{PasskeyRow, Rows, Summary};
use super::seal::SealKey;
use super::totp::Totp;
use crate::signon::sql::SqlDb;
use rusqlite::Connection;

fn rfc_secret() -> Totp {
    Totp::from_bytes(b"12345678901234567890".to_vec())
}

#[test]
fn codes_match_rfc_6238() {
    let app = rfc_secret();
    for (time, eight) in [
        (59_u64, 94_287_082_u32),
        (1_111_111_109, 7_081_804),
        (1_111_111_111, 14_050_471),
        (1_234_567_890, 89_005_924),
        (2_000_000_000, 69_279_037),
        (20_000_000_000, 65_353_130),
    ] {
        let step = Totp::step_of(time);
        assert_eq!(app.truncated(step) % 100_000_000, eight, "at {time}");
        assert_eq!(app.code_at(step), format!("{:06}", eight % 1_000_000));
    }
    assert_eq!(app.base32(), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
}

#[test]
fn a_code_is_taken_a_step_either_side_and_once() {
    let app = rfc_secret();
    let now = 1_111_111_111;
    let step = Totp::step_of(now);
    assert_eq!(app.check(&app.code_at(step), now, None), Some(step));
    assert_eq!(app.check(&app.code_at(step - 1), now, None), Some(step - 1));
    assert_eq!(app.check(&app.code_at(step + 1), now, None), Some(step + 1));
    assert_eq!(app.check(&app.code_at(step + 2), now, None), None);
    assert_eq!(app.check(&app.code_at(step), now, Some(step)), None, "used");
    assert_eq!(app.check(&app.code_at(step - 1), now, Some(step)), None);
    assert_eq!(app.check("12345", now, None), None);
    assert_eq!(app.check("abcdef", now, None), None);
}

#[test]
fn the_address_names_the_box_and_hides_nothing_else() {
    let uri = rfc_secret().uri("eva", "box.local");
    assert!(uri.starts_with("otpauth://totp/LosOS%3Aeva%40box%2Elocal?secret="));
    assert!(uri.ends_with("&issuer=LosOS&algorithm=SHA1&digits=6&period=30"));
}

#[test]
fn a_sealed_secret_opens_for_its_person_only() {
    let key = SealKey::from_material(&[7_u8; 40]).expect("key");
    let sealed = key.seal("eva", b"secret").expect("sealed");
    assert!(!sealed.windows(6).any(|w| w == b"secret"));
    assert_eq!(key.open("eva", &sealed).as_deref(), Some(&b"secret"[..]));
    assert_eq!(key.open("oma", &sealed), None);
    let other = SealKey::from_material(&[8_u8; 40]).expect("key");
    assert_eq!(other.open("eva", &sealed), None);
    assert!(SealKey::from_material(b"short").is_err());
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("key");
    let made = SealKey::load(&path).expect("made");
    let again = SealKey::load(&path).expect("read");
    assert_eq!(
        again
            .open("eva", &made.seal("eva", b"x").expect("s"))
            .as_deref(),
        Some(&b"x"[..])
    );
}

#[test]
fn rows_round_trip_and_a_step_is_used_once() {
    let db = SqlDb::from_connection(Connection::open_in_memory().expect("db"));
    let rows = Rows::new(&db);
    rows.create().expect("tables");
    assert_eq!(rows.summary("eva").expect("read"), Summary::default());
    rows.put_app("eva", b"sealed", 10, 100).expect("put");
    assert_eq!(
        rows.app("eva").expect("read").map(|a| a.used_step),
        Some(Some(10))
    );
    assert!(!rows.use_step("eva", 10).expect("use"));
    assert!(rows.use_step("eva", 11).expect("use"));
    let key = PasskeyRow {
        id: vec![1, 2, 3],
        name: "eva".into(),
        label: "laptop".into(),
        cose: vec![9],
        sign_count: 0,
        created: 5,
        used: None,
    };
    rows.add_passkey(&key).expect("add");
    assert!(rows.add_passkey(&key).is_err(), "one id once");
    rows.touch_passkey(&key.id, 4, 6).expect("touch");
    let kept = rows.passkey(&key.id).expect("read").expect("there");
    assert_eq!((kept.sign_count, kept.used), (4, Some(6)));
    let handle = rows.handle_or("eva", b"first").expect("handle");
    assert_eq!(rows.handle_or("eva", b"second").expect("handle"), handle);
    assert!(rows.any("eva").expect("any"));
    assert!(!rows.remove_passkey("oma", &key.id).expect("not hers"));
    rows.remove_all("eva").expect("reset");
    assert!(!rows.any("eva").expect("any"));
    assert_eq!(rows.handle("eva").expect("read"), None);
}

#[test]
fn challenges_are_taken_once_and_in_time() {
    let pending = Pending::default();
    let challenge = pending.challenge(Purpose::SignIn, 100).expect("made");
    assert_eq!(pending.take(&challenge, 101), Some(Purpose::SignIn));
    assert_eq!(pending.take(&challenge, 102), None);
    let late = pending.challenge(Purpose::SignIn, 100).expect("made");
    assert_eq!(pending.take(&late, 100 + Window::Ceremony.value()), None);
    pending.elevate("digest", 100);
    assert!(pending.elevated_until("digest", 399).is_some());
    assert!(pending.elevated_until("digest", 400).is_none());
    pending.hold_app("eva", rfc_secret(), 100);
    assert!(pending.held_app("eva", 699).is_some());
    assert!(pending.held_app("eva", 700).is_none());
}

#[test]
fn a_session_file_from_before_carried_passkeys_keeps_its_keys() {
    let conn = Connection::open_in_memory().expect("db");
    conn.execute_batch(
        "CREATE TABLE passkeys (
           id BLOB PRIMARY KEY, name TEXT NOT NULL, label TEXT NOT NULL, cose BLOB NOT NULL,
           sign_count INTEGER NOT NULL, created INTEGER NOT NULL, used INTEGER);
         INSERT INTO passkeys VALUES (x'0102', 'eva', 'laptop', x'09', 3, 5, NULL);",
    )
    .expect("old table");
    let db = SqlDb::from_connection(conn);
    let rows = Rows::new(&db);
    rows.create().expect("tables");
    rows.create().expect("twice");
    let kept = rows.passkey(&[1, 2]).expect("read").expect("there");
    assert_eq!((kept.label.as_str(), kept.sign_count), ("laptop", 3));
    rows.handle_or("eva", b"hers").expect("handle");
    assert_eq!(
        rows.handle_of(&[1, 2], "eva").expect("read").as_deref(),
        Some(&b"hers"[..])
    );
    assert!(rows.serves(&[1, 2], "any.name").expect("read"));
}
