use super::super::Replacement;
use super::Sample;
use crate::records::{Permission, Repo, Visibility};
use alloc::string::{String, ToString};

fn repo(id: i64, name: &str, visibility: Visibility) -> Repo {
    Repo::build()
        .id(id)
        .owner_id(1)
        .owner("eva".to_string())
        .name(name.to_string())
        .description(String::new())
        .private(visibility != Visibility::Public)
        .visibility(visibility)
        .default_branch("main".to_string())
        .fork_of(None)
        .chat_room(None)
        .created("2026-01-01T00:00:00Z".to_string())
        .updated("2026-01-01T00:00:00Z".to_string())
        .done()
}

#[test]
fn a_replaced_pull_request_says_by_what() {
    let beans = repo(1, "beans", Visibility::Private);
    let sha = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(
        Replacement::Pull(20).comment(&beans, &beans),
        "Replaced by [#20](/repos/eva/beans/pulls/20)."
    );
    assert_eq!(
        Replacement::Commit(sha.to_string()).comment(&beans, &beans),
        "Replaced by [0123456](/repos/eva/beans/commits?sha=0123456789abcdef0123456789abcdef01234567)."
    );
}

#[test]
fn another_repository_is_named_unless_it_is_private() {
    let beans = repo(1, "beans", Visibility::Public);
    let peas = repo(2, "peas", Visibility::Public);
    let secret = repo(3, "secret", Visibility::Private);
    assert_eq!(
        Replacement::Pull(20).comment(&beans, &peas),
        "Replaced by [eva/peas#20](/repos/eva/peas/pulls/20)."
    );
    assert_eq!(
        Replacement::Commit("0123456789".to_string()).comment(&beans, &peas),
        "Replaced by [eva/peas@0123456](/repos/eva/peas/commits?sha=0123456789)."
    );
    assert_eq!(
        Replacement::Pull(20).comment(&beans, &secret),
        "Replaced by a change in a private repository."
    );
}

#[test]
fn only_its_author_and_a_code_owner_replace_a_pull_request() {
    let eva_wrote = Sample::pull();
    assert!(Sample::who("eva", Permission::Read).replace(&eva_wrote, false));
    assert!(!Sample::who("eva", Permission::None).replace(&eva_wrote, false));
    assert!(!Sample::who("jana", Permission::Admin).replace(&eva_wrote, false));
    assert!(Sample::who("jana", Permission::Write).replace(&eva_wrote, true));
    assert!(!Sample::who("jana", Permission::Read).replace(&eva_wrote, true));
}
