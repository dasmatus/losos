use alloc::string::ToString as _;

use super::Options;
use crate::record::Record;
use alloc::collections::BTreeMap;

fn parse(name: &str, value: &str) -> anyhow::Result<Options> {
    Options::parse(&BTreeMap::from([(name.to_string(), value.to_string())]))
}

#[test]
fn sizes_and_copies_are_read() {
    assert_eq!(parse("size", "64M").expect("size").new_blocks(), 16_384);
    assert_eq!(parse("size", "1GiB").expect("size").new_blocks(), 262_144);
    assert_eq!(parse("copies", "5").expect("copies").new_copies(), 5);
    let usual = Options::parse(&BTreeMap::new()).expect("none");
    assert_eq!((usual.new_blocks(), usual.new_copies()), (2_621_440, 3));
}

#[test]
fn a_volume_that_is_there_has_to_be_as_asked_for() {
    let there = Record::build()
        .name("db".into())
        .id("1".into())
        .blocks(16_384)
        .boxes(["a", "b", "c"].map(Into::into).into())
        .sealed(false)
        .done();
    let suit = |name: &str, value: &str| {
        let asked = parse(name, value).expect("options");
        asked.suit("db", &there).map_err(|error| error.to_string())
    };
    assert_eq!(suit("size", "64M"), Ok(()));
    assert_eq!(suit("copies", "3"), Ok(()));
    let size = suit("size", "128M").expect_err("another size");
    assert_eq!(size, "db exists with another size");
    let copies = suit("copies", "2").expect_err("another count");
    assert_eq!(copies, "db exists with 3 copies");
    let any = Options::parse(&BTreeMap::new()).expect("none");
    any.suit("db", &there).expect("nothing asked for");
}

#[test]
fn what_makes_no_sense_is_refused() {
    for (name, value) in [
        ("size", "10"),
        ("size", "G"),
        ("size", "1M"),
        ("size", "99999999T"),
        ("copies", "0"),
        ("copies", "6"),
        ("color", "red"),
    ] {
        assert!(parse(name, value).is_err(), "{name}={value}");
    }
}
