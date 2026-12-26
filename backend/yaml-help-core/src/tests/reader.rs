use alloc::{format, string::String, vec::Vec};

use crate::{
    entry::{Role, Step},
    reader::Reader,
};

/// Every entry as `path=text`, keys as their path alone.
fn read(text: &str) -> Vec<String> {
    let entries = Reader::read(text).into_iter().map(|entry| {
        let steps = entry.path().iter().map(|step| match step {
            Step::Key(name) => name.clone(),
            Step::Item(at) => format!("{at}"),
        });
        let path = steps.collect::<Vec<_>>().join(".");
        match entry.role() {
            Role::Key => path,
            Role::Block => format!("{path}|{}", entry.text()),
            _ => format!("{path}={}", entry.text()),
        }
    });
    entries.collect()
}

#[test]
fn mappings_and_lists_have_their_places() {
    let text = "a:\n  - b: 1\n    c: x y # not this\n  - d\ne: \"q: r\"\n";
    assert_eq!(
        read(text),
        [
            "a",
            "a.0.b",
            "a.0.b=1",
            "a.0.c",
            "a.0.c=x y",
            "a.1=d",
            "e",
            "e=q: r"
        ]
    );
}

#[test]
fn a_list_may_stand_in_the_column_of_its_key() {
    let text = "a:\n  steps:\n  - run: x\n  - run: y\n  next: z\n";
    let read = read(text);
    assert_eq!(
        read[2..],
        [
            "a.steps.0.run",
            "a.steps.0.run=x",
            "a.steps.1.run",
            "a.steps.1.run=y",
            "a.next",
            "a.next=z"
        ]
    );
}

#[test]
fn text_under_a_bar_is_no_yaml() {
    let text = "a:\n  - run: |\n      x: 1\n\n      - y\n    name: z\n";
    assert_eq!(
        read(text),
        [
            "a",
            "a.0.run",
            "a.0.run|      x: 1\n\n      - y",
            "a.0.name",
            "a.0.name=z"
        ]
    );
}

#[test]
fn brackets_hold_lists_and_mappings() {
    let text = "a: [b, {c: 1, d}, [e]]\nf: {g: [h,\n  i], j: }\nk: l\n";
    assert_eq!(
        read(text),
        [
            "a", "a.0=b", "a.1.c", "a.1.c=1", "a.1=d", "a.2.0=e", "f", "f.g", "f.g.0=h", "f.g.1=i",
            "f.j", "k", "k=l"
        ]
    );
}

#[test]
fn what_is_not_finished_hides_nothing_after_it() {
    assert_eq!(read("a: [b\nc: d\n"), ["a", "a.0=b", "c", "c=d"]);
    assert_eq!(read("a:\n  b\nc: 1\n"), ["a", "a=b", "c", "c=1"]);
    assert_eq!(read("a: 'b\nc: 1\n"), ["a", "a=b", "c", "c=1"]);
    assert_eq!(read("- - a\n  - b\n- c"), ["0.0=a", "0.1=b", "1=c"]);
}

#[test]
fn a_value_goes_on_over_deeper_lines() {
    assert_eq!(
        read("if: a &&\n  b\nc: 1\n"),
        ["if", "if=a && b", "c", "c=1"]
    );
}

#[test]
fn anchors_tags_and_other_documents_are_passed_over() {
    let text = "---\na: &x\n  b: !!str 1\nc: *x\n---\nd: 1\n";
    assert_eq!(read(text), ["a", "a.b", "a.b=1", "c"]);
}

#[test]
fn any_text_can_be_read() {
    for text in [
        "[", "{", "{:", "[,", "- ", "-", ":", "\"", "a: '", "a: |", "}", "é: ü", "{a", "a: [}",
        "? b", "\t- x",
    ] {
        let _ = Reader::read(text);
    }
}
