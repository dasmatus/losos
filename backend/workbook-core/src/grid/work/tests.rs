use super::{GridWork, RowRefs};
use serde_json::json;

#[test]
fn reads_and_text_are_charged() {
    let long = "x".repeat(2048);
    let rows = [json!({ "_row": 1 }), json!({ "_row": 2, "A": long })];
    let refs = RowRefs::new(1, [(2, 2)].into());
    // One for the formula, one for its own row, three for the long one.
    let mut work = GridWork::within(&rows, 5, 4);
    assert_eq!(work.read(&refs, 0).unwrap(), [(1, 2)]);
    assert!(work.read(&refs, 0).unwrap_err().contains("too many"));
    work.made(&json!("text")).unwrap();
    assert!(work.made(&json!("t")).unwrap_err().contains("too much"));
}
