//! The import against a database shaped and sealed as Authelia's: secrets
//! open under each schema's key, a carried app takes the codes the old
//! secret makes, passkeys keep their handle and counter, a second run
//! changes nothing, and what cannot be carried is named.

use super::authelia::{AutheliaDb, AutheliaPasskey};
use super::carry::Carry;
use super::report::{Kind, Reason, Report};
use super::source::Source;
use crate::signon::factor::rows::Rows;
use crate::signon::factor::seal::SealKey;
use crate::signon::factor::totp::Totp;
use crate::signon::sql::SqlDb;

fn material() -> &'static str {
    "5f1c0e9a7b2d4c6e8f0a1b3c5d7e9f1a2b4c6d8e0f1a3b5c7d9e1f2a4b6c8d0e"
}

fn seal() -> SealKey {
    SealKey::from_material(&[3_u8; 40]).expect("key")
}

fn rfc_secret() -> &'static str {
    "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"
}

fn cose() -> Vec<u8> {
    let mut point = vec![0xa5, 0x01, 0x02, 0x03, 0x26, 0x20, 0x01, 0x21, 0x58, 0x20];
    point.extend([7_u8; 32]);
    point.extend([0x22, 0x58, 0x20]);
    point.extend([9_u8; 32]);
    point
}

fn passkey<'a>(id: &'a [u8], cose: &'a [u8], rp_id: &'a str) -> AutheliaPasskey<'a> {
    AutheliaPasskey::build()
        .rp_id(rp_id)
        .name("eva")
        .label("Laptop")
        .id(id)
        .cose(cose)
        .sign_count(41)
        .handle(Some("handle-of-eva-on-this-name"))
        .legacy(false)
        .done()
}

fn import(dir: &tempfile::TempDir, db: &SqlDb, now: u64) -> Report {
    let source = Source::open(&dir.path().join("db.sqlite3")).expect("source");
    let carry =
        Carry::new(source, format!("{}\n", material()).as_bytes(), seal(), now).expect("carry");
    let rows = Rows::new(db);
    rows.create().expect("tables");
    carry.run(&rows).expect("run")
}

#[test]
fn every_schema_opens_and_a_carried_app_takes_the_old_codes() {
    for version in [24, 25, 29] {
        let dir = tempfile::tempdir().expect("dir");
        let db = AutheliaDb::make(&dir.path().join("db.sqlite3"), version, material());
        db.add_app("eva", ("SHA1", 6, 30), rfc_secret());
        drop(db);
        let db = SqlDb::memory().expect("db");
        let now = 1_111_111_111;
        let report = import(&dir, &db, now);
        assert_eq!((report.apps().carried(), report.schema()), (1, version));
        let row = Rows::new(&db).app("eva").expect("read").expect("kept");
        let secret = seal().open("eva", row.sealed()).expect("opens for eva");
        let app = Totp::from_bytes(secret);
        let original = Totp::from_bytes(b"12345678901234567890".to_vec());
        let next = Totp::step_of(now) + 1;
        assert_eq!(
            app.check(&original.code_at(next), now, row.used_step()),
            Some(next)
        );
        assert_eq!(
            app.check(&original.code_at(next - 1), now, row.used_step()),
            None,
            "the step of the run counts as used"
        );
    }
}

#[test]
fn a_passkey_keeps_its_id_key_counter_handle_and_name() {
    let dir = tempfile::tempdir().expect("dir");
    let db = AutheliaDb::make(&dir.path().join("db.sqlite3"), 29, material());
    let cose = cose();
    db.add_passkey(&passkey(b"credential-one", &cose, "box.local"));
    drop(db);
    let db = SqlDb::memory().expect("db");
    let report = import(&dir, &db, 2_000_000_000);
    assert_eq!(report.passkeys().carried(), 1);
    let rows = Rows::new(&db);
    let kept = rows
        .passkey(b"credential-one")
        .expect("read")
        .expect("kept");
    assert_eq!(
        (kept.name().as_str(), kept.label().as_str()),
        ("eva", "Laptop")
    );
    assert_eq!((kept.cose(), kept.sign_count()), (&cose, 41));
    assert_eq!(
        (kept.created(), kept.used()),
        (1_740_823_200, Some(1_743_582_600))
    );
    assert_eq!(
        rows.handle_of(b"credential-one", "eva")
            .expect("read")
            .as_deref(),
        Some(&b"handle-of-eva-on-this-name"[..])
    );
    assert!(rows.serves(b"credential-one", "box.local").expect("read"));
    assert!(!rows
        .serves(b"credential-one", "other.example")
        .expect("read"));
}

#[test]
fn a_second_run_changes_nothing_and_a_factor_set_up_here_stays() {
    let dir = tempfile::tempdir().expect("dir");
    let db = AutheliaDb::make(&dir.path().join("db.sqlite3"), 29, material());
    db.add_app("eva", ("SHA1", 6, 30), rfc_secret());
    db.add_app("oma", ("SHA1", 6, 30), rfc_secret());
    let cose = cose();
    db.add_passkey(&passkey(b"credential-one", &cose, "box.local"));
    drop(db);
    let db = SqlDb::memory().expect("db");
    let rows = Rows::new(&db);
    rows.create().expect("tables");
    rows.put_app("oma", b"her own app", 5, 6).expect("put");
    let first = import(&dir, &db, 1_000);
    assert_eq!((first.apps().carried(), first.apps().present()), (1, 1));
    let before = rows.app("eva").expect("read");
    let second = import(&dir, &db, 9_000);
    assert_eq!((second.apps().carried(), second.apps().present()), (0, 2));
    assert_eq!(
        (second.passkeys().carried(), second.passkeys().present()),
        (0, 1)
    );
    assert_eq!(rows.app("eva").expect("read"), before);
    let oma = rows.app("oma").expect("read").expect("kept");
    assert_eq!(*oma.sealed(), b"her own app");
}

#[test]
fn what_cannot_be_carried_is_named_without_secrets() {
    let dir = tempfile::tempdir().expect("dir");
    let db = AutheliaDb::make(&dir.path().join("db.sqlite3"), 29, material());
    db.add_app("eva", ("SHA256", 8, 60), rfc_secret());
    let cose = cose();
    db.add_passkey(&passkey(b"no-name", &cose, ""));
    let mut legacy = passkey(b"old-u2f", &cose, "box.local");
    legacy.set_legacy(true);
    legacy.set_label("Old key");
    db.add_passkey(&legacy);
    let mut odd = passkey(b"odd-kind", b"\xa1\x01\x02", "box.local");
    odd.set_label("Odd");
    db.add_passkey(&odd);
    drop(db);
    let db = SqlDb::memory().expect("db");
    let report = import(&dir, &db, 1_000);
    assert_eq!((report.apps().found(), report.apps().carried()), (1, 0));
    assert_eq!(
        (report.passkeys().found(), report.passkeys().carried()),
        (3, 0)
    );
    let reasons: Vec<(Kind, Reason)> = report
        .skipped()
        .iter()
        .map(|skipped| (skipped.kind(), *skipped.reason()))
        .collect();
    assert_eq!(
        reasons,
        [
            (Kind::App, Reason::NotDefaultApp),
            (Kind::Passkey, Reason::NoName),
            (Kind::Passkey, Reason::LegacyU2f),
            (Kind::Passkey, Reason::KeyKind),
        ]
    );
    assert_eq!(
        report.skipped()[0].detail().as_deref(),
        Some("SHA256, 8 digits, 60 s")
    );
    let json = serde_json::to_string(&report).expect("json");
    assert!(json.contains("\"not-default-app\""));
    assert!(!json.contains(rfc_secret()));
}
