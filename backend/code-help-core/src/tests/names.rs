use alloc::vec::Vec;

use super::Written;

#[test]
fn names_can_be_used_where_they_stand() {
    let script = "const a = 1;\nfunction draw(b) {\n  let c = \"\";\n  |\n}\nconst d = 2;";
    let written = Written::new("javascript", script);
    for name in ["a", "b", "c", "d", "draw", "losos", "document", "const"] {
        assert!(written.has(name), "{name}");
    }
    let after = Written::new("javascript", "function draw(b) { let c; }\n|");
    assert!(after.has("draw") && !after.has("b") && !after.has("c"));
}

#[test]
fn a_name_says_what_it_holds() {
    let shape = |script| Written::new("javascript", script).shape();
    let is = |script, says: &str| assert_eq!(shape(script).as_deref(), Some(says), "{script}");
    is("const a = 1; |a", "a: number");
    is("const a = [\"x\"]; |a", "a: string[]");
    is(
        "const s = await losos.metric(\"box.status\"); s.st|ate",
        "state: Progress",
    );
    is("losos.th|eme", "theme: Theme");
    is("|losos", "losos: WidgetBridge");
    is("losos.metric(\"uptime.da|ys\")", "\"uptime.days\"");
}

#[test]
fn state_and_collections_are_followed_in_an_app() {
    let app = "function App() {\n  const [name, setName] = useState(\"\");\n  const jobs = useCollection(\"jobs\");\n  jobs.add({ title: name, done: false });\n  return <Card>{jobs.items.map((job) => job.|)}</Card>;\n}";
    let written = Written::new("jsx", app);
    assert!(written.has("title") && written.has("done") && written.has("id"));
    let app = "function App() {\n  const [name, setName] = useState(\"\");\n  return <Input onChange={(event) => setName(event.target.|)} />;\n}";
    assert!(Written::new("jsx", app).has("checked"));
    let app = "const [name, setName] = useState(\"\");\nna|me";
    assert_eq!(
        Written::new("jsx", app).shape().as_deref(),
        Some("name: string")
    );
}

#[test]
fn the_app_has_the_names_the_box_accepts() {
    use losos_documents_core::app_source::Names;
    let offered = Written::new("jsx", "const a = |;").names();
    let accepted = [Names::Hooks, Names::Components, Names::Data];
    let missing: Vec<&str> = accepted
        .iter()
        .flat_map(|names| names.all())
        .copied()
        .filter(|name| *name != "Fragment" && !offered.iter().any(|offer| offer == name))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
    let members = Written::new("jsx", "losos.|").names();
    assert_eq!(members.len(), Names::Losos.all().len());
}
