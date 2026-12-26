//! RFC 6238's own vectors, a used code refused, and a secret's two texts.

use super::totp::Totp;
use alloc::format;
use alloc::string::ToString;
use alloc::vec;
use losos_people_core::random::{NoRandom, Random};

struct Counted;

impl Random for Counted {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom> {
        for (value, byte) in (1_u8..).zip(bytes) {
            *byte = value;
        }
        Ok(())
    }
}

struct Dry;

impl Random for Dry {
    fn fill(&self, _: &mut [u8]) -> Result<(), NoRandom> {
        Err(NoRandom)
    }
}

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
fn a_secret_longer_than_a_block_is_hashed_first() {
    // RFC 2104: a key over the 64-byte block is used as its digest.
    let long = Totp::from_bytes(vec![0xaa; 80]);
    let hashed = Totp::from_bytes(<sha1::Sha1 as sha1::Digest>::digest([0xaa; 80]).to_vec());
    assert_eq!(long.truncated(7), hashed.truncated(7));
}

#[test]
fn a_fresh_secret_is_160_random_bits() {
    let app = Totp::fresh(&Counted).expect("random");
    assert_eq!(app.bytes(), (1..=20).collect::<alloc::vec::Vec<u8>>());
    assert_eq!(app.base32(), "AEBAGBAFAYDQQCIKBMGA2DQPCAIREEYU");
    let error = Totp::fresh(&Dry).expect_err("no bytes");
    assert_eq!(error.to_string(), "no random bytes for a secret");
}
