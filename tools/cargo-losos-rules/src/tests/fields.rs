//! Rule 10: struct fields stay private.

use super::super::rule::Finding;
use crate::fields::OpenFieldCheck;

fn open(source: &str, in_tests: bool) -> Vec<String> {
    let file = syn::parse_file(source).expect("parses");
    OpenFieldCheck::check(&file, in_tests)
        .into_iter()
        .map(Finding::into_what)
        .collect()
}

#[test]
fn every_kind_of_pub_opens_a_field() {
    let source =
        "pub struct Door { pub key: u8, pub(crate) lock: u8, pub(super) hinge: u8, wood: u8 } \
                  struct Pair(pub u8, u8);";
    assert_eq!(
        open(source, false),
        [
            "field `Door.key` is open",
            "field `Door.lock` is open",
            "field `Door.hinge` is open",
            "field `Pair.0` is open",
        ]
    );
}

#[test]
fn enums_and_test_code_are_left_alone() {
    assert_eq!(open("pub enum Shape { Box { side: u8 } }", false), [""; 0]);
    assert_eq!(open("struct Door { pub key: u8 }", true), [""; 0]);
    assert_eq!(
        open(
            "#[cfg(test)] mod tests { struct Door { pub key: u8 } }",
            false
        ),
        [""; 0]
    );
}
