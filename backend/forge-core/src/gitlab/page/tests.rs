use super::Page;
use crate::import::{Address, Asked, Site, Source};

#[test]
fn a_project_goes_by_its_whole_path() {
    let source = Address::new("gitlab.com", "a/b/c").unwrap();
    let source = Source::new(Site::Gitlab, &source);
    let notes = Page::Notes(4, 2).path(&source);
    assert_eq!(
        notes,
        "/projects/a%2Fb%2Fc/issues/4/notes?sort=asc&order_by=created_at&per_page=100&page=2"
    );
}
