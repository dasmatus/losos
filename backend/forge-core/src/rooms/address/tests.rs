use super::RoomNames;

#[test]
fn logins_become_chat_addresses() {
    let who =
        |login| RoomNames::address(login, "mattbox.local", "notshared", "@matus:mattbox.local");
    assert_eq!(who("eva@kitchenbox.local"), "@eva:kitchenbox.local");
    assert_eq!(who("notshared"), "@matus:mattbox.local");
    assert_eq!(who("jana"), "@jana:mattbox.local");
}

#[test]
fn a_plain_name_is_safe_in_a_path() {
    assert!(RoomNames::is_plain("losos-config_2.0"));
    for bad in ["", "..", ".git", "a/b", "a b", "ž"] {
        assert!(!RoomNames::is_plain(bad), "{bad}");
    }
    assert!(RoomNames::is_plain(&"a".repeat(100)));
    assert!(!RoomNames::is_plain(&"a".repeat(101)));
}
