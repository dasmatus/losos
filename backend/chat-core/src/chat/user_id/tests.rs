use super::UserId;

#[test]
fn a_user_id_gives_its_name_back_on_its_own_server_only() {
    let eva = UserId::of("eva", "mattbox.local");
    assert_eq!(eva, "@eva:mattbox.local");
    assert_eq!(UserId::name_on(&eva, "mattbox.local"), Some("eva"));
    assert_eq!(UserId::name_on(&eva, "box.local"), None);
    assert_eq!(UserId::name_on("eva:mattbox.local", "mattbox.local"), None);
    assert_eq!(UserId::local(&eva), "eva");
    assert_eq!(UserId::local("eva"), "eva");
}
