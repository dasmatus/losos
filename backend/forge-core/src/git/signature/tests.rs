use super::Signature;
use crate::records::User;
use alloc::string::String;

#[test]
fn an_account_without_a_name_or_address_signs_with_its_login() {
    let mut user = User::build()
        .id(1)
        .login("Eva".into())
        .full_name(String::new())
        .email(String::new())
        .is_admin(false)
        .created(String::new())
        .is_bot(false)
        .matrix_id(None)
        .done();
    let plain = Signature::of(&user);
    assert_eq!((&*plain.name, &*plain.email), ("Eva", "eva@localhost"));
    user.set_full_name("Eva Novak".into());
    user.set_email("eva@example.org".into());
    let full = Signature::of(&user);
    assert_eq!(full.environment()[0], ("GIT_AUTHOR_NAME", "Eva Novak"));
    assert_eq!(
        full.environment()[3],
        ("GIT_COMMITTER_EMAIL", "eva@example.org")
    );
}
