use super::*;
use crate::wiki::sample::Sample;
use alloc::vec;

#[test]
fn a_wiki_is_cloned_from_beside_its_repository() {
    assert_eq!(
        Site::clone_url("https://box.local/git/Eva/Garden.git"),
        "https://box.local/git/Eva/Garden.wiki.git"
    );
    assert_eq!(Site::clone_url("odd"), "odd");
}

#[test]
fn a_reader_may_not_write() {
    assert!(Site::check_writable(Permission::Write).is_ok());
    let refused = Site::check_writable(Permission::Read).unwrap_err();
    assert_eq!(refused.status(), 403);
    assert_eq!(
        *refused.message(),
        "You may read this wiki but not change it."
    );
}

#[test]
fn the_directory_counts_the_pages_it_lists() {
    let repo = Sample::repo();
    let site = Site::of(&repo);
    assert_eq!(site.order(), ("eva".into(), "garden".into()));
    let page = |path: &str| (path.to_string(), "aa".to_string(), 5);
    let pages = Pages::among(vec![page("_Sidebar.md"), page("Home.md")]);
    assert_eq!(
        site.row(Permission::Read, &pages, None),
        json!({
            "owner": "Eva",
            "repo": "Garden",
            "full_name": "Eva/Garden",
            "description": "Beds",
            "visibility": "private",
            "writable": false,
            "pages": 1,
            "home": "Home",
            "updated": null,
            "html_url": "/wiki/Eva/Garden",
        })
    );
}
