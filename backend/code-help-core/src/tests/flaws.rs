use alloc::string::ToString;

use super::Written;

/// The one flaw of a file.
fn is(format: &str, text: &str, marked: &str, says: &str) {
    let flaws = Written::new(format, text).flaws();
    assert_eq!(flaws, [(marked.to_string(), says.to_string())], "{text}");
}

fn none(format: &str, text: &str) {
    assert_eq!(Written::new(format, text).flaws(), [], "{text}");
}

#[test]
fn what_does_not_exist_is_marked() {
    is(
        "javascript",
        "losos.mertic(\"box.status\");",
        "mertic",
        "codeHelp.flaw.member",
    );
    is(
        "javascript",
        "losos.metric(\"box.stats\");",
        "\"box.stats\"",
        "codeHelp.flaw.reading",
    );
    is(
        "javascript",
        "losos.file(\"dta.json\");",
        "\"dta.json\"",
        "codeHelp.flaw.file",
    );
    is(
        "javascript",
        "if (losos.theme === \"drak\") {}",
        "\"drak\"",
        "codeHelp.flaw.choice",
    );
    let app = "function App() { return <Badge tne=\"ok\">a</Badge>; }";
    is("jsx", app, "tne", "codeHelp.flaw.prop");
    let app = "function App() { return <Badge tone=\"okay\">a</Badge>; }";
    is("jsx", app, "\"okay\"", "codeHelp.flaw.choice");
    let app = "function App() { const all = useCollection(\"a\"); return <Button onClick={() => all.append({})} />; }";
    is("jsx", app, "append", "codeHelp.flaw.member");
}

#[test]
fn what_works_is_not_marked() {
    none("javascript", "const list = await losos.metric(\"apps.list\");\nfor (const app of list.apps) { document.body.append(app.name); }");
    none(
        "javascript",
        "losos.palette[\"--ink\"]; losos.palette.anything; document.titel;",
    );
    none("jsx", "function App() {\n  const jobs = useCollection(\"jobs\");\n  return <Page title=\"Jobs\">{jobs.items.map((job) => <Card key={job.id}>{job.title}</Card>)}</Page>;\n}");
    none("jsx", "function App() {\n  const [on, setOn] = useState(false);\n  return <Button variant={on ? \"primary\" : \"ghost\"} onClick={() => setOn(!on)}>{on ? \"on\" : \"off\"}</Button>;\n}");
    none("css", "a { color: var(--accent) }");
}

#[test]
fn a_broken_script_is_marked_where_it_breaks() {
    let html = "<p>é</p>\n<script>\nconst = 1;\n</script>";
    let flaws = Written::new("html", html).flaws();
    assert_eq!(flaws[0].0, "=");
    let flaws = Written::new("jsx", "function App() { return <Page>; }").flaws();
    assert_ne!(flaws, []);
    let flaws = Written::new("jsx", "function App() { return <Crad />; }").flaws();
    assert_eq!(flaws.len(), 1);
    assert_eq!(flaws[0].0, "Crad");
}

#[test]
fn one_mistake_is_said_once() {
    for app in ["all.map(String)", "losos.metrc"] {
        let app = alloc::format!(
            "function App() {{ const all = useCollection(\"a\"); return <Page>{{{app}}}</Page>; }}"
        );
        assert_eq!(Written::new("jsx", &app).flaws().len(), 1, "{app}");
    }
}
