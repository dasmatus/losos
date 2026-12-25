use super::{Digest, Stretched, Stretching};
use crate::oauth::codes::Opaque;
use core::num::NonZeroU32;

/// Knows one kept hash, of the secret `hunter22`.
struct Expecting<'h>(Stretched<'h>);

impl Stretching for Expecting<'_> {
    fn matches(&self, kept: Stretched<'_>, secret: &[u8]) -> bool {
        kept == self.0 && secret == b"hunter22"
    }
}

/// Must not be asked.
struct Unasked;

impl Stretching for Unasked {
    fn matches(&self, _kept: Stretched<'_>, _secret: &[u8]) -> bool {
        panic!("a SHA-256 digest is not stretched")
    }
}

#[test]
fn a_sha256_digest_matches_its_secret_only() {
    let hex = Opaque::digest("open sesame");
    let digest = Digest::parse(&hex).expect("hex");
    assert!(digest.matches("open sesame", &Unasked));
    assert!(!digest.matches("open sesam", &Unasked));
}

#[test]
fn a_pbkdf2_digest_is_handed_on_as_kept() {
    let digest = Digest::parse("$pbkdf2-sha512$1000$./8$AAE").expect("crypt");
    let kept = Stretched::build()
        .wide(true)
        .rounds(NonZeroU32::new(1000).expect("rounds"))
        .salt(&[0xfb, 0xff])
        .hash(&[0, 1])
        .done();
    assert!(digest.matches("hunter22", &Expecting(kept)));
    assert!(!digest.matches("hunter23", &Expecting(kept)));
}

#[test]
fn other_text_is_refused() {
    for text in [
        "",
        "abc",
        "$argon2id$v=19$x$y",
        "$pbkdf2-sha512$0$AA$AA",
        &"g".repeat(64),
    ] {
        assert!(Digest::parse(text).is_err(), "{text}");
    }
}
