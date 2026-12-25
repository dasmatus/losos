//! An example sent back is seen.

use crate::builder::Kind;

#[test]
fn an_example_sent_back_is_named_unless_it_was_asked_for() {
    let turns = Kind::App.messages();
    let disk = turns.last().unwrap()["content"].as_str().unwrap();
    // A fix for a chore chart that came back as the disk example, as
    // the small model once sent it.
    assert_eq!(
        Kind::App
            .copied_example(disk, "A chore chart for the kids")
            .as_deref(),
        Some("Show how full the disk is.")
    );
    assert_eq!(
        Kind::App.copied_example(disk, "How full is the disk?"),
        None
    );
    let chores = "function App() {\n  const chores = useCollection(\"chores\");\n  const [task, setTask] = useState(\"\");\n  return (\n    <Page title=\"Chores\">\n      <Input label=\"Task\" value={task} onChange={setTask} />\n      <Button onClick={() => chores.add({ task })}>Add</Button>\n    </Page>\n  );\n}";
    assert_eq!(
        Kind::App.copied_example(chores, "A chore chart for the kids"),
        None
    );
}
