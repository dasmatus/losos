use super::*;

#[test]
fn names_smb_conf_keeps_for_itself_get_a_suffix() {
    assert_eq!(Account::share_name("homes"), "homes-files");
    assert_eq!(Account::share_name("global"), "global-files");
    assert_eq!(Account::share_name("eva"), "eva");
}
