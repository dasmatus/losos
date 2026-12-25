//! The compute window as the page reads it.

use super::super::*;
use super::Page;

#[test]
fn the_window_is_said_and_a_refusal_keeps_its_status() {
    let (ci, _mesh, _forge, dir) = setup(false);
    let page = Page {
        ci: Arc::new(ci),
        admin: false,
    };
    let overview = page.all("query", "ciOverview", "");
    let window = json!({ "start": "23:00", "end": "07:00" });
    assert_eq!(overview["window"], window);
    assert_eq!(overview["canChange"], false);
    assert_eq!(page.refusal("{ ciRunRead(id: 99) { id } }"), 404);
    let lend = r#"mutation { ciRunnerLend(input: { lend: "always" }) { lend } }"#;
    assert_eq!(page.refusal(lend), 403);
    let _ = std::fs::remove_dir_all(dir);
}
