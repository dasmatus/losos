use super::*;

#[test]
fn a_missing_address_is_null_and_the_room_adds_up() {
    let account = Account {
        login: "eva",
        name: "Eva",
        email: "",
        last_login: 5000,
        free: 3,
        used: 1,
        relative: 25.0,
    };
    let document = account.document();
    assert_eq!(document["email"], Value::Null);
    assert_eq!(document["quota"]["total"], 4);
    assert_eq!(document["quota"]["relative"], 25.0);
    assert_eq!(Account::total(u64::MAX, 1), u64::MAX);
}
