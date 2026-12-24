//! RFC 8949's own examples (Appendix A), and what the reader refuses.

use super::cbor::{Cbor, Field, Value};
use alloc::boxed::Box;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

fn read(hex: &str) -> Option<Value> {
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
        .collect();
    Cbor::whole(&bytes)
}

#[test]
fn reads_the_rfc_examples() {
    let int = Value::Integer;
    for (hex, want) in [
        ("00", int(0)),
        ("17", int(23)),
        ("1818", int(24)),
        ("1903e8", int(1000)),
        ("1bffffffffffffffff", int(18_446_744_073_709_551_615)),
        ("20", int(-1)),
        ("3863", int(-100)),
        ("3bffffffffffffffff", int(-18_446_744_073_709_551_616)),
        ("40", Value::Bytes(vec![])),
        ("4401020304", Value::Bytes(vec![1, 2, 3, 4])),
        ("6449455446", Value::Text("IETF".into())),
        ("83010203", Value::Array(vec![int(1), int(2), int(3)])),
        ("f4", Value::Simple(20)),
        ("f97c00", Value::Float),
        (
            "c11a514b67b0",
            Value::Tagged(1, Box::new(int(1_363_896_240))),
        ),
    ] {
        assert_eq!(read(hex), Some(want), "{hex}");
    }
    let map = read("a26161016162820203").expect("a map");
    assert_eq!(Cbor::number(&map, Field::Text("a")), Some(1));
    let cose = read("a201020326").expect("a map");
    assert_eq!(Cbor::number(&cose, Field::Number(3)), Some(-7));
    assert_eq!(Cbor::bytes(&cose, Field::Number(1)), None);
}

#[test]
fn refuses_what_an_authenticator_never_writes_or_cannot_hold() {
    for hex in [
        "5f42010243030405ff", // indefinite length
        "4401",               // shorter than it says
        "5bffffffffffffffff", // a length past the end
        "9bffffffffffffffff", // a count past the end
        "1c",                 // a reserved argument
        "62c328",             // text that is not UTF-8
        "0000",               // something after the value
    ] {
        assert_eq!(read(hex), None, "{hex}");
    }
    let deep = format!("{}00", "81".repeat(20));
    assert_eq!(read(&deep), None, "too deep");
    assert_eq!(Cbor::first(&[0x01, 0xff]), Some((Value::Integer(1), 1)));
}
