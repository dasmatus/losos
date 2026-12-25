use super::*;

#[test]
fn a_role_is_one_of_three() {
    let role = |role: &str| MemberRole { role: role.into() }.permission();
    assert_eq!(role("write"), Ok(Permission::Write));
    assert_eq!(
        role("none"),
        Err(Refusal::bad("A role is read, write or admin."))
    );
}
