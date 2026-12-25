use super::Options;
use std::collections::HashMap;

fn parse(name: &str, value: &str) -> anyhow::Result<Options> {
    Options::parse(&HashMap::from([(name.to_string(), value.to_string())]))
}

#[test]
fn sizes_and_copies_are_read() {
    assert_eq!(parse("size", "64M").expect("size").new_blocks(), 16_384);
    assert_eq!(parse("size", "1GiB").expect("size").new_blocks(), 262_144);
    assert_eq!(parse("copies", "5").expect("copies").new_copies(), 5);
    let usual = Options::parse(&HashMap::new()).expect("none");
    assert_eq!((usual.new_blocks(), usual.new_copies()), (2_621_440, 3));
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
