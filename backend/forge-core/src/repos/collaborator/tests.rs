use super::*;
use crate::accounts::sample::Sample as Account;
use crate::repos::sample::Sample;

#[test]
fn someone_from_another_box_is_named_by_address_or_login() {
    let address = CollaboratorAsk::from_another_box;
    for who in ["@eva:kitchenbox.local", "eva@kitchenbox.local"] {
        assert_eq!(address(who).unwrap(), "@eva:kitchenbox.local");
    }
    for who in ["eva", "@eva", "Eva@kitchenbox.local", "eva@bad_host"] {
        assert_eq!(*address(who).unwrap_err().message(), "No such account.");
    }
}

#[test]
fn a_level_is_write_unless_asked_and_never_admin_for_another_box() {
    let repo = Sample::repo("matus", "garden");
    let ask = |level: Option<&str>| CollaboratorAsk {
        permission: level.map(String::from),
    };
    let mut eva = Account::user(2, "eva");
    assert_eq!(ask(None).level_for(&eva, &repo), Ok(Permission::Write));
    assert_eq!(
        ask(Some("admin")).level_for(&eva, &repo),
        Ok(Permission::Admin)
    );
    assert_eq!(
        *ask(Some("none"))
            .level_for(&eva, &repo)
            .unwrap_err()
            .message(),
        "permission is read, write or admin"
    );
    eva.set_matrix_id(Some("@eva:kitchenbox.local".into()));
    assert!(ask(Some("admin")).level_for(&eva, &repo).is_err());
    assert_eq!(
        ask(Some("read")).level_for(&eva, &repo),
        Ok(Permission::Read)
    );
    let owner = Account::user(1, "matus");
    assert_eq!(
        *ask(Some("none"))
            .level_for(&owner, &repo)
            .unwrap_err()
            .message(),
        "The owner already has every right."
    );
}
