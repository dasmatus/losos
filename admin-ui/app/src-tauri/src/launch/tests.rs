use super::Launch;

#[test]
fn only_the_session_starts_it_without_a_window() {
    let hidden = |line: &str| Launch::hidden(line.split(' ').map(str::to_string));
    assert!(hidden("losos-app --tray"));
    assert!(hidden("losos-app --sync https://box.local"));
    assert!(!hidden("losos-app"));
    assert!(!hidden("losos-app --trays"));
}
