use alloc::{string::String, vec::Vec};

use crate::{AppCheck, Syntax};

/// The letters each mistake marks, and its sentence without the line.
fn found(source: &str) -> Vec<(String, String)> {
    let check = AppCheck::of(source);
    let found = check.found().iter();
    found
        .map(|found| (source[found.range().clone()].into(), found.bare().clone()))
        .collect()
}

fn marked(source: &str) -> Vec<String> {
    found(source)
        .into_iter()
        .map(|(marked, _)| marked)
        .collect()
}

#[test]
fn an_app_without_a_mistake_is_ready_to_run() {
    let source = "import { useState } from 'react';\nexport default function App() {\n  const [n] = useState(0);\n  return <Page>{n}</Page>;\n}";
    let check = AppCheck::of(source);
    assert_eq!(*check.found(), []);
    assert_eq!(check.entry().as_deref(), Some("App"));
    let script = check.script().clone().unwrap_or_default();
    assert!(!script.contains("import") && !script.contains("export"));
    // Every letter stays where it was.
    assert_eq!(script.len(), source.len());
    assert_eq!(script.find("function"), source.find("function"));
}

#[test]
fn a_mistake_is_marked_where_it_stands() {
    let app = |body: &str| alloc::format!("function App() {{\n  {body}\n}}");
    let is = |body: &str, marks: &str| assert_eq!(marked(&app(body)), [marks], "{body}");
    is("return <Grid />;", "Grid");
    is("return <Page>{rowz}</Page>;", "rowz");
    is("alert('hi'); return <Page />;", "alert");
    is("return <Page>{losos.data}</Page>;", "data");
    is("const a = b; const b = 1; return a;", "b");
    is(
        "const a = useCollection(\"a\"); return a.map(b => b);",
        "map",
    );
    assert_eq!(
        marked("import a from 'b';\nfunction App() {}"),
        ["import a from 'b';"]
    );
}

#[test]
fn a_sentence_comes_with_its_line_and_without() {
    let check = AppCheck::of("function App() {\n  return <Page>{rowz}</Page>;\n}");
    let found = &check.found()[0];
    assert!(found.says().starts_with("Line 2: rowz is used"));
    assert!(found.bare().starts_with("rowz is used"));
}

#[test]
fn a_file_that_does_not_parse_has_nothing_to_run() {
    let check = AppCheck::of("function App() { return <Page>; }");
    assert_eq!(*check.script(), None);
    assert_ne!(*check.found(), []);
    assert_eq!(AppCheck::of(" \n").found().len(), 1);
}

#[test]
fn a_script_of_a_widget_has_no_tags_in_it() {
    assert_eq!(Syntax::Script.check("const a = await b;"), []);
    assert_ne!(Syntax::Script.check("const a = <b />;"), []);
}
