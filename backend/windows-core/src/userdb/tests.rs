use super::*;

#[test]
fn only_records_made_here_are_removed() {
    let mut kept = Kept::default();
    kept.0.insert("losos-win-eva.user".into());
    assert!(!kept.is_stale("losos-win-eva.user", None));
    assert!(kept.is_stale("losos-win-ada.user", None));
    assert!(kept.is_stale("59000.group", Some("losos-win-ada.group")));
    assert!(!kept.is_stale("59000.group", Some("someone.group")));
    assert!(!kept.is_stale("someone.user", None));
    assert!(!kept.is_stale("losos-win-ada.txt", None));
}
