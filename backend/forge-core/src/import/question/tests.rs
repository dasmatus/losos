use super::{Asked, Question};
use crate::import::{Address, Site, Source, Whose};

#[test]
fn each_site_is_asked_in_its_own_words() {
    let on = |site, path: &str| Source::new(site, &Address::new("x.org", path).unwrap());
    for (source, question, path) in [
        (on(Site::Github, "a/b"), Question::About, "/repos/a/b"),
        (
            on(Site::Gitlab, "a/b/c"),
            Question::About,
            "/projects/a%2Fb%2Fc",
        ),
        (
            on(Site::Bitbucket, "a/b"),
            Question::About,
            "/repositories/a/b",
        ),
        (
            on(Site::Git, "a"),
            Question::About,
            "/info/refs?service=git-upload-pack",
        ),
        (
            on(Site::Gitlab, "a/b"),
            Question::Owner,
            "/groups/a%2Fb?with_projects=false",
        ),
        (on(Site::Gitlab, "a"), Question::People, "/users?username=a"),
        (
            on(Site::Forgejo, "a"),
            Question::Theirs(Whose::Person, 2),
            "/users/a/repos?limit=50&page=2",
        ),
        (
            on(Site::Github, "a"),
            Question::Theirs(Whose::Mine, 1),
            "/user/repos?affiliation=owner&per_page=100&page=1",
        ),
        (
            on(Site::Github, "a"),
            Question::Theirs(Whose::Group, 1),
            "/orgs/a/repos?per_page=100&page=1",
        ),
    ] {
        assert_eq!(question.path(&source), path);
    }
}
