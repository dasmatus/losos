use super::Grep;

#[test]
fn a_hit_is_a_path_a_line_and_its_text() {
    let grep = Grep {
        commit: "ab",
        needle: "water",
        pathspec: "*.md",
        per_file: 3,
    };
    let hits = grep
        .parse(0, "ab:Home.md\x002\x00Water the beans.\nab:odd\n", "")
        .unwrap();
    assert_eq!(hits, [("Home.md".into(), 2, "Water the beans.".into())]);
    assert_eq!(grep.parse(1, "", "").unwrap().len(), 0);
    assert_eq!(
        grep.parse(2, "", "fatal: x\n").unwrap_err(),
        "git grep failed: fatal: x"
    );
    assert_eq!(grep.args()[6..9], ["--max-count=3", "-e", "water"]);
}
