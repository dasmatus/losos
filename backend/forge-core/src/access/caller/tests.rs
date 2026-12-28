use super::*;
use alloc::string::ToString;
use alloc::vec;

fn user(id: i64, login: &str) -> User {
    User::build()
        .id(id)
        .login(login.to_string())
        .full_name(String::new())
        .email(String::new())
        .is_admin(false)
        .created(String::new())
        .is_bot(false)
        .matrix_id(None)
        .done()
}

fn remote(id: i64, login: &str) -> User {
    user(id, login).with_matrix_id(Some("@eva:kitchenbox.local".to_string()))
}

fn repo(visibility: Visibility) -> Repo {
    Repo::build()
        .id(7)
        .owner_id(1)
        .owner("notshared".to_string())
        .name("r".to_string())
        .description(String::new())
        .private(visibility != Visibility::Public)
        .visibility(visibility)
        .default_branch("main".to_string())
        .fork_of(None)
        .created(String::new())
        .updated(String::new())
        .chat_room(None)
        .done()
}

fn token(scope: &str) -> Token {
    Token::build()
        .id(1)
        .user_id(1)
        .name("t".to_string())
        .last_eight(String::new())
        .scopes(vec![scope.to_string()])
        .created(String::new())
        .last_used(None)
        .done()
}

#[test]
fn permission_follows_ownership_shares_and_visibility() {
    let (private, internal, public) = (
        repo(Visibility::Private),
        repo(Visibility::Internal),
        repo(Visibility::Public),
    );
    let owner = Caller::person(user(1, "notshared"));
    let jana = Caller::person(user(2, "jana"));
    let none = Permission::None;
    assert_eq!(owner.permission(&private, none), Permission::Admin);
    assert_eq!(jana.permission(&private, none), Permission::None);
    assert_eq!(
        jana.permission(&private, Permission::Write),
        Permission::Write
    );
    assert_eq!(jana.permission(&internal, none), Permission::Read);
    assert_eq!(Caller::nobody().permission(&private, none), none);
    assert_eq!(Caller::nobody().permission(&internal, none), none);
    assert_eq!(Caller::nobody().permission(&public, none), Permission::Read);
    assert_eq!(
        Caller::admin().permission(&private, none),
        Permission::Admin
    );
}

#[test]
fn a_share_is_looked_up_only_where_it_decides() {
    let repo = repo(Visibility::Private);
    let boss = user(3, "boss").with_is_admin(true);
    assert_eq!(Caller::person(user(1, "notshared")).share_of(&repo), None);
    assert_eq!(Caller::person(boss).share_of(&repo), None);
    assert_eq!(Caller::nobody().share_of(&repo), None);
    assert_eq!(Caller::admin().share_of(&repo), None);
    assert_eq!(Caller::person(user(2, "jana")).share_of(&repo), Some(2));
    // An account of another box is never the owner of anything here.
    assert_eq!(Caller::person(remote(1, "eva@k")).share_of(&repo), Some(1));
}

#[test]
fn a_person_from_another_box_reads_what_is_public_and_pushes_to_their_own_branches() {
    let eva = Caller::person(remote(9, "eva@kitchenbox.local"));
    let none = Permission::None;
    assert_eq!(eva.permission(&repo(Visibility::Internal), none), none);
    let read = eva.permission(&repo(Visibility::Public), none);
    assert_eq!(read, Permission::Read);
    assert_eq!(
        eva.own_branches(read).as_deref(),
        Some("refs/heads/eva@kitchenbox.local/")
    );
    assert_eq!(eva.own_branches(Permission::Write), None);
    assert_eq!(eva.own_branches(none), None);
    let reader = Caller::with_token(remote(9, "eva@k"), &token("read:repository"));
    assert_eq!(reader.own_branches(read), None);
    let jana = Caller::person(user(2, "jana"));
    assert_eq!(jana.own_branches(Permission::Read), None);
}

#[test]
fn a_token_never_does_more_than_its_scopes() {
    let reads = Caller::with_token(user(1, "notshared"), &token("read:repository"));
    assert_eq!(reads.repo_access(Permission::Admin), Permission::Read);
    let other = Caller::with_token(user(2, "jana"), &token("read:user"));
    assert_eq!(other.repo_access(Permission::Read), Permission::None);
    assert_eq!(other.repo_access(Permission::Admin), Permission::None);
    let writes = Caller::with_token(user(2, "jana"), &token("write:repository"));
    assert_eq!(writes.repo_access(Permission::Admin), Permission::Admin);
}

#[test]
fn only_the_owner_of_a_namespace_makes_a_repository_by_pushing() {
    let jana = Caller::person(user(2, "jana"));
    assert!(jana.may_make_under("Jana").is_some());
    assert!(jana.may_make_under("notshared").is_none());
    let reads = Caller::with_token(user(2, "jana"), &token("read:repository"));
    assert!(reads.may_make_under("jana").is_none());
    assert!(Caller::admin().may_make_under("jana").is_none());
}

#[test]
fn nobody_is_asked_who_they_are_and_a_person_is_told() {
    let jana = Caller::person(user(2, "jana"));
    assert_eq!(Caller::nobody().finds_nothing().status(), 401);
    assert_eq!(jana.finds_nothing(), Refusal::missing("repository"));
    assert_eq!(Caller::admin().finds_nothing().status(), 404);
    assert_eq!(Caller::nobody().falls_short(Permission::Read).status(), 401);
    assert_eq!(jana.falls_short(Permission::None).status(), 404);
    assert_eq!(jana.falls_short(Permission::Read).status(), 403);
}
