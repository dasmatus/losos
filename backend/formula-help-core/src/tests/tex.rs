use alloc::{string::ToString, vec::Vec};

use losos_editor_core::Language;

use super::Written;
use crate::{Tex, TexFile};

#[test]
fn a_backslash_offers_commands() {
    let offers = Written::in_tex("x + \\fr|").expect("suggestions");
    assert_eq!(*offers.range(), 4..7);
    assert_eq!(
        Written::snippet(Some(offers), "\\frac"),
        "\\frac{${1}}{${2}}"
    );
    let names = Written::names(Written::in_tex("\\|"));
    assert!(names.contains(&"\\alpha".to_string()) && names.contains(&"\\sin".to_string()));
    // A line break is a command of its own.
    assert_eq!(
        *Written::in_tex("a \\\\al|").expect("suggestions").range(),
        6..6
    );
}

#[test]
fn an_environment_comes_with_its_end() {
    let closed = Written::snippet(Written::in_tex("\\begin{pm|}"), "pmatrix");
    assert_eq!(
        closed,
        "pmatrix} ${1} & ${2} \\\\ ${3} & ${4} \\end{pmatrix"
    );
    let open = Written::snippet(Written::in_tex("\\begin{|"), "gathered");
    assert_eq!(open, "gathered} ${1} \\\\ ${2} \\end{gathered}");
}

#[test]
fn only_the_open_environment_ends() {
    let text = "\\begin{cases} \\begin{matrix} a \\end{matrix} \\end{|}";
    assert_eq!(Written::names(Written::in_tex(text)), ["cases"]);
    assert!(Written::in_tex("\\end{|}").is_none());
}

#[test]
fn a_word_under_the_pointer_says_what_it_draws() {
    let tex = Tex::new("\\frac{\\pi}{2} \\begin{cases} x \\end{cases}".to_string());
    let shape = |at| tex.hover(at).map(|hover| hover.shape().clone());
    assert_eq!(shape(2).as_deref(), Some("\\frac{top}{bottom}"));
    assert_eq!(shape(8).as_deref(), Some("\\pi \u{3c0}"));
    assert!(shape(23).is_some_and(|shape| shape.starts_with("\\begin{cases}")));
    assert_eq!(shape(11), None);
}

#[test]
fn mistakes_are_where_they_are() {
    let unknown = "\u{e9} \\fract{1}{2}";
    let found = Written::flaws(&Tex::new(unknown.to_string()), unknown);
    assert_eq!(found, [("command".to_string(), "\\fract".to_string())]);

    let both = "\\fract x^2^3";
    let found = Written::flaws(&Tex::new(both.to_string()), both);
    let under: Vec<&str> = found.iter().map(|(_, under)| under.as_str()).collect();
    assert_eq!(under, ["\\fract", "^"]);

    let cut = "\\frac{1}";
    let found = Written::flaws(&Tex::new(cut.to_string()), cut);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, "}");
}

#[test]
fn a_formula_too_deep_or_too_long_is_not_parsed() {
    let deep = "{".repeat(40);
    let found = Written::flaws(&Tex::new(deep.clone()), &deep);
    assert_eq!(found[0].0, "deep");
    let long = "x".repeat(5000);
    let found = Written::flaws(&Tex::new(long.clone()), &long);
    assert_eq!(found[0].0, "long");
}

#[test]
fn a_document_is_helped_with_in_its_formulas() {
    let text = "Costs \\$5 % $no$\nand $\\al$ then \\[ x \\] and\n\\begin{align*} \\pi \\end{align*} $o\n\nText";
    let file = TexFile::new(text.to_string());
    let inside: Vec<&str> = file
        .formulas()
        .into_iter()
        .map(|part| &text[part])
        .collect();
    assert_eq!(inside, ["\\al", " x ", " \\pi ", "o"]);
    let at = text.find("$\\al").expect("a formula") + 4;
    let offers = file.offers(at).expect("suggestions");
    assert_eq!(*offers.range(), at - 3..at);
    let pi = text.find("\\pi").expect("pi");
    assert_eq!(file.hover(pi + 1).expect("a symbol").range().start, pi);
    assert!(file.offers(2).is_none());
    assert_eq!(file.flaws(), []);
}
