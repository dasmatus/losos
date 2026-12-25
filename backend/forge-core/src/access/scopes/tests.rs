use super::*;

#[test]
fn scopes_are_families_and_write_implies_read() {
    let s = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert!(Scopes::allow(
        &s(&["write:repository"]),
        "repository",
        false
    ));
    assert!(Scopes::allow(&s(&["write:repository"]), "repository", true));
    assert!(!Scopes::allow(&s(&["read:repository"]), "repository", true));
    assert!(!Scopes::allow(&s(&["read:user"]), "repository", false));
    assert!(Scopes::allow(&s(&["all"]), "admin", true));
    assert!(Scopes::checked(&s(&["write:repository", "read:user"])).is_ok());
    assert!(Scopes::checked(&s(&[])).is_err());
    assert!(Scopes::checked(&s(&["write:everything"])).is_err());
    assert!(Scopes::checked(&s(&["sudo"])).is_err());
}

#[test]
fn a_checked_list_is_sorted_and_holds_each_scope_once() {
    let asked = ["write:issue", "all", "write:issue"].map(String::from);
    assert_eq!(Scopes::checked(&asked).unwrap(), ["all", "write:issue"]);
    assert!(Scopes::checked(&Scopes::of_a_guest()).is_ok());
}
