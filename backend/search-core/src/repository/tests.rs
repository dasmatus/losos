use super::RepositoryName;

#[test]
fn wikis_and_odd_names_are_left_out() {
    assert_eq!(RepositoryName::of_folder("books.git"), Some("books"));
    assert_eq!(RepositoryName::of_folder("my.site.git"), Some("my.site"));
    for folder in ["books.wiki.git", "books", ".git", "a b.git"] {
        assert_eq!(RepositoryName::of_folder(folder), None, "{folder}");
    }
}
