//! Rules 1, 2, 4, 5 and 7 on small sources.

use crate::rule::Rule;
use crate::syntax::SyntaxCheck;

fn rules(source: &str) -> Vec<Rule> {
    SyntaxCheck::check(&syn::parse_file(source).expect("parses"), false)
        .into_iter()
        .map(|finding| finding.rule())
        .collect()
}

#[test]
fn a_free_function_is_found_and_methods_are_not() {
    assert_eq!(rules("fn helper() {}"), [Rule::FreeFunction]);
    assert_eq!(
        rules("struct Thing; impl Thing { fn run(&self) {} }"),
        [] as [Rule; 0]
    );
    assert_eq!(rules("trait Run { fn run(&self) {} }"), [] as [Rule; 0]);
}

#[test]
fn main_and_test_functions_are_free_to_be_free() {
    assert_eq!(rules("fn main() {}"), [] as [Rule; 0]);
    assert_eq!(rules("#[test] fn works() {}"), [] as [Rule; 0]);
    assert_eq!(rules("#[tokio::test] async fn works() {}"), [] as [Rule; 0]);
    assert_eq!(
        rules("#[proc_macro] pub fn generate(input: Stream) -> Stream { input }"),
        [] as [Rule; 0]
    );
    assert_eq!(
        rules("#[cfg(test)] mod tests { fn helper() {} }"),
        [] as [Rule; 0]
    );
    assert_eq!(
        SyntaxCheck::check(&syn::parse_file("fn helper() {}").expect("parses"), true),
        [] as [crate::rule::Finding; 0]
    );
}

#[test]
fn a_function_nested_in_a_function_is_free() {
    assert_eq!(
        rules("struct Thing; impl Thing { fn run(&self) { fn inner() {} } }"),
        [Rule::FreeFunction]
    );
}

#[test]
fn constants_and_statics_are_found_in_impls_too() {
    assert_eq!(rules("const LIMIT: u8 = 1;"), [Rule::Constant]);
    assert_eq!(rules("static NAME: &str = \"\";"), [Rule::Constant]);
    assert_eq!(
        rules("struct Thing; impl Thing { const LIMIT: u8 = 1; }"),
        [Rule::Constant]
    );
    assert_eq!(rules("trait Limits { const LIMIT: u8; }"), [Rule::Constant]);
    assert_eq!(
        rules("struct Thing; impl Thing { const fn new() -> Self { Thing } }"),
        [] as [Rule; 0]
    );
}

#[test]
fn allow_and_expect_attributes_are_found() {
    assert_eq!(rules("#![allow(dead_code)]"), [Rule::AllowAttribute]);
    assert_eq!(
        rules("#[expect(unused)] struct Thing;"),
        [Rule::AllowAttribute]
    );
    assert_eq!(
        rules("#[cfg_attr(test, allow(clippy::pedantic))] struct Thing;"),
        [Rule::AllowAttribute]
    );
    assert_eq!(
        rules("#[cfg_attr(test, derive(Debug))] struct Thing;"),
        [] as [Rule; 0]
    );
    assert_eq!(
        rules("struct Thing; impl Thing { fn run(&self) { #[allow(unused)] let value = 1; } }"),
        [Rule::AllowAttribute]
    );
}

#[test]
fn unsafe_code_is_found() {
    let found = rules(
        "struct Thing; unsafe impl Send for Thing {} \
         impl Thing { unsafe fn raw(&self) {} fn run(&self) { unsafe { } } } \
         unsafe trait Raw {}",
    );
    assert_eq!(
        found,
        [
            Rule::UnsafeCode,
            Rule::UnsafeCode,
            Rule::UnsafeCode,
            Rule::UnsafeCode
        ]
    );
}

#[test]
fn one_letter_names_are_found_but_not_conventional_ones() {
    assert_eq!(rules("struct A;"), [Rule::ShortName]);
    assert_eq!(
        rules("struct Point { x: i32, y: i32, z: i32 }"),
        [Rule::ShortName]
    );
    assert_eq!(
        rules("struct Thing; impl Thing { fn run(&self, a: u8, i: usize, n: usize) {} }"),
        [Rule::ShortName]
    );
    assert_eq!(rules("trait Go { fn f(&self); }"), [Rule::ShortName]);
    assert_eq!(rules("struct Wrap<T>(T);"), [] as [Rule; 0]);
    assert_eq!(
        rules("trait Show { fn fmt(&self, f: &mut fmt::Formatter<'_>); }"),
        [] as [Rule; 0]
    );
    assert_eq!(
        rules("struct Thing; impl Thing { fn run(&self, _: u8) { let _ = |a: u8| a; } }"),
        [] as [Rule; 0]
    );
    assert_eq!(
        rules("#[cfg(test)] mod tests { struct A; }"),
        [] as [Rule; 0]
    );
}
