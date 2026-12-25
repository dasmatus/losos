use super::*;

#[test]
fn a_problem_reaches_the_webview_whole() {
    let f = Failure::from(Problem::new("losos::path", "no").help("try /api"));
    let v = serde_json::to_value(f).unwrap();
    assert_eq!(v["code"], "losos::path");
    assert_eq!(v["message"], "no");
    assert_eq!(v["help"], "try /api");
}
