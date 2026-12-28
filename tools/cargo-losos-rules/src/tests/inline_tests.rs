//! Rule 9: a source file only declares its tests.

use crate::inline_tests::InlineTestCheck;

fn count(source: &str, in_tests: bool) -> usize {
    let file = syn::parse_file(source).expect("parses");
    InlineTestCheck::check(&file, in_tests).len()
}

#[test]
fn a_declared_test_file_is_fine() {
    assert_eq!(count("#[cfg(test)] mod tests;", false), 0);
    assert_eq!(
        count("#[cfg(test)] #[path = \"door_tests.rs\"] mod tests;", false),
        0
    );
    assert_eq!(count("#[cfg(test)] extern crate std;", false), 0);
    assert_eq!(count("#[test] fn opens() {}", true), 0);
}

#[test]
fn a_test_module_counts_once_whatever_it_holds() {
    let source = "#[cfg(test)] mod tests { #[test] fn opens() {} #[test] fn shuts() {} }";
    assert_eq!(count(source, false), 1);
}

#[test]
fn tests_and_test_helpers_outside_a_module_count_each() {
    assert_eq!(count("#[test] fn opens() {}", false), 1);
    assert_eq!(count("#[cfg(test)] use std::fmt;", false), 1);
    assert_eq!(count("#[cfg(test)] impl Door {}", false), 1);
    assert_eq!(
        count(
            "impl Door { #[cfg(test)] fn fake() {} fn real() {} }",
            false
        ),
        1
    );
    assert_eq!(count("mod inner { #[cfg(test)] fn helper() {} }", false), 1);
}
