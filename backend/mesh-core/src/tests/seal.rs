use alloc::format;

use crate::{Fault, MeshKey, Seal, Signed};

fn key(byte: u8) -> MeshKey {
    MeshKey::from_hex(&format!("{byte:02x}").repeat(32)).unwrap()
}

fn text() -> &'static str {
    "{ ... }:\n{\n  losos.hostName = \"mattbox\";\n}\n"
}

#[test]
fn a_seal_verifies_against_the_key_that_made_it() {
    let alpha = key(1);
    let seal = alpha.seal(text(), "alpha", 1_800_000_000);
    let signed = Seal::verify(Some(&seal), text(), &[alpha.public()]).unwrap();
    // `git show` through the installer trims the file; that is the same text.
    assert!(Seal::verify(Some(&seal), text().trim(), &[alpha.public()]).is_ok());
    assert_eq!(*signed.box_name(), "alpha");
    assert_eq!(signed.at(), 1_800_000_000);
    assert_eq!(*signed.key(), alpha.public());
    assert!(alpha.public().starts_with("ed25519:"));
}

#[test]
fn an_unsigned_or_untrusted_text_is_refused() {
    let alpha = key(1);
    let mallory = key(2);
    assert_eq!(
        Seal::verify(None, text(), &[alpha.public()]),
        Err(Fault::Unsigned)
    );
    let seal = mallory.seal(text(), "alpha", 1);
    assert!(matches!(
        Seal::verify(Some(&seal), text(), &[alpha.public()]),
        Err(Fault::Untrusted { .. })
    ));
    // Nobody trusted at all is the same refusal, never a pass.
    assert!(Seal::verify(Some(&seal), text(), &[]).is_err());
}

#[test]
fn any_change_to_the_text_box_or_time_breaks_the_seal() {
    let alpha = key(1);
    let trusted = [alpha.public()];
    let seal = alpha.seal(text(), "alpha", 100);
    let changed = text().replace("mattbox", "evilbox");
    assert_eq!(
        Seal::verify(Some(&seal), &changed, &trusted),
        Err(Fault::Forged)
    );
    let renamed = seal.replace("box alpha", "box beta");
    assert_eq!(
        Seal::verify(Some(&renamed), text(), &trusted),
        Err(Fault::Forged)
    );
    let redated = seal.replace("at 100", "at 999");
    assert_eq!(
        Seal::verify(Some(&redated), text(), &trusted),
        Err(Fault::Forged)
    );
}

#[test]
fn a_malformed_file_names_the_line() {
    let trusted = [key(1).public()];
    for (bad, line) in [
        ("", "losos mesh signature v1"),
        ("losos mesh signature v1\nbox Not/A/Name\n", "box"),
        ("losos mesh signature v1\nbox alpha\nat soon\n", "at"),
        ("losos mesh signature v1\nbox alpha\nat 1\n", "key"),
    ] {
        assert_eq!(
            Seal::verify(Some(bad), text(), &trusted),
            Err(Fault::Malformed(line))
        );
    }
}

#[test]
fn time_refuses_the_future_and_rollbacks() {
    let signed = Signed::build()
        .box_name("alpha".into())
        .key(key(1).public())
        .at(1000)
        .done();
    assert!(signed.check_time(1000, None).is_ok());
    assert!(signed.check_time(800, Some(1000)).is_ok());
    assert!(signed.check_time(600, None).is_err(), "from the future");
    assert!(signed.check_time(1000, Some(1001)).is_err(), "a rollback");
}
