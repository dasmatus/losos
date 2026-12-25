use super::*;

fn good() -> &'static str {
    r#"function App() {
  const notes = useCollection("notes");
  const [text, setText] = useState("");
  return (
    <Page title="Notes">
      <Input label="Note" value={text} onChange={e => setText(e.target.value)} />
      <Button onClick={() => notes.add({ text })}>Add</Button>
      {notes.items.map(n => <Text key={n.id}>{n.text}</Text>)}
    </Page>
  );
}"#
}

#[test]
fn an_app_that_uses_only_what_the_frame_has_compiles_and_is_mounted() {
    let checked = check(good());
    assert!(checked.problems().is_empty(), "{:?}", checked.problems());
    let code = checked.code().clone().expect("compiled");
    assert!(code.contains("React.createElement(Page"), "{code}");
    assert!(code.contains("window.LosOS.mount(App);"));
    assert!(!code.contains("<Page"));
}

#[test]
fn a_syntax_error_is_named_with_its_line() {
    let source = "function App() {\n  return <Page title=\"x\">\n    <Button onClick={() => go(}>Go</Button>\n  </Page>;\n}";
    let checked = check(source);
    assert!(checked.code().is_none());
    assert!(
        checked.problems()[0].starts_with("Line 3 has a syntax error"),
        "{:?}",
        checked.problems()
    );
}

#[test]
fn a_component_or_name_that_does_not_exist_is_a_problem() {
    let source = "function App() {\n  const x = useFetch('/a');\n  return <Page><DataGrid rows={rowz} /></Page>;\n}";
    let checked = check(source);
    assert!(checked.code().is_some(), "it still compiles");
    let all = checked.problems().join("\n");
    assert!(
        all.contains("Line 2: there is no hook called useFetch"),
        "{all}"
    );
    assert!(
        all.contains("Line 3: there is no component called DataGrid"),
        "{all}"
    );
    assert!(
        all.contains("Line 3: rowz is used but never defined"),
        "{all}"
    );
}

#[test]
fn a_name_read_before_the_line_that_makes_it_is_named_with_both_lines() {
    // A small model's fix, as it wrote it: the first choice is read
    // before the list exists, and the app stops as it starts.
    let source = "function App() {\n  const [child, setChild] = useState(children[0]);\n  const children = [\"Ann\", \"Bob\"];\n  return <Page><Text>{child}</Text></Page>;\n}";
    let checked = check(source);
    assert!(checked.code().is_some(), "it still compiles");
    assert_eq!(
            *checked.problems(),
            ["Line 2: children is used before line 3, which makes it, so the app stops as it starts. Move line 3 above line 2."]
        );
    // Read inside a handler written above it, the name is made by the
    // time the handler runs; and a function is there from the start.
    let fine = "function App() {\n  function add() { items.add({ n: count }); }\n  const items = useCollection(\"items\");\n  const count = total();\n  function total() { return 1; }\n  return <Page><Button onClick={add}>Add</Button></Page>;\n}";
    assert_eq!(*check(fine).problems(), Vec::<String>::new());
}

#[test]
fn a_collection_sorted_or_mapped_as_if_it_were_a_list_is_named() {
    // The contacts app a small model wrote: the collection itself sorted.
    let source = "function App() {\n  const contacts = useCollection(\"contacts\");\n  const sorted = contacts.sort((a, b) => a.name.localeCompare(b.name));\n  return <Page>{sorted.map(c => <Text key={c.id}>{c.name}</Text>)}</Page>;\n}";
    let checked = check(source);
    assert!(checked.code().is_some(), "it still compiles");
    assert_eq!(
            *checked.problems(),
            ["Line 3: contacts is a collection, not a list: its entries are contacts.items. Write contacts.items.sort instead of contacts.sort."]
        );
    let fine = "function App() {\n  const notes = useCollection(\"notes\");\n  return <Page>{notes.items.map(n => <Text key={n.id}>{n.title}</Text>)}<Button onClick={() => notes.add({ title: 'x' })}>Add</Button></Page>;\n}";
    assert_eq!(*check(fine).problems(), Vec::<String>::new());
}

#[test]
fn storage_and_dialogs_that_do_not_work_in_the_frame_are_named() {
    let source = "function App() {\n  localStorage.setItem('a', '1');\n  alert('hi');\n  return <Page />;\n}";
    let all = check(source).problems().join("\n");
    assert!(all.contains("localStorage does not work"), "{all}");
    assert!(all.contains("alert does not work"), "{all}");
}

#[test]
fn imports_of_react_and_exports_are_dropped_and_other_packages_are_problems() {
    let source = "import React, { useState } from 'react';\nimport { Card } from '@mui/material';\n\nexport default function App() {\n  const [n] = useState(0);\n  return <Page><Card>{n}</Card></Page>;\n}";
    let checked = check(source);
    assert_eq!(checked.problems().len(), 1, "{:?}", *checked.problems());
    assert!(checked.problems()[0].contains("Line 2: the app imports \"@mui/material\""));
    let code = checked.code().clone().expect("compiled");
    assert!(!code.contains("import "), "{code}");
    assert!(!code.contains("export"), "{code}");
}

#[test]
fn a_component_named_after_the_app_is_the_app() {
    let checked = check("function Header() { return <Text>Hi</Text>; }\nconst TodoApp = () => <Page><Header /></Page>;");
    assert!(checked.problems().is_empty(), "{:?}", checked.problems());
    assert!(checked
        .code()
        .as_ref()
        .unwrap()
        .contains("window.LosOS.mount(TodoApp);"));
}

#[test]
fn code_with_no_component_is_told_to_write_one() {
    let checked = check("const x = 1;");
    assert!(checked.code().is_none());
    assert!(checked.problems()[0].contains("There is no App component"));
}

#[test]
fn a_losos_member_the_frame_lacks_is_named() {
    let checked =
        check("function App() { losos.data.get('x'); return <Page>{losos.lang}</Page>; }");
    assert_eq!(checked.problems().len(), 1, "{:?}", *checked.problems());
    assert!(checked.problems()[0].contains("losos.data does not exist"));
}

#[test]
fn the_app_declaring_a_hook_itself_still_compiles() {
    let checked = check("const { useState } = React;\nfunction App() { const [a] = useState(1); return <Page>{a}</Page>; }");
    assert!(checked.ok(), "{:?}", checked.problems());
}
