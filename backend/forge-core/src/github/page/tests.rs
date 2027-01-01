use super::Page;
use crate::import::{Address, Asked, Site, Source};

#[test]
fn the_paths_of_the_api() {
    let on = |site| Source::new(site, &Address::new("x.org", "eva/notes").unwrap());
    let (github, forgejo) = (on(Site::Github), on(Site::Forgejo));
    assert_eq!(
        Page::Pulls(3).path(&github),
        "/repos/eva/notes/pulls?state=all&sort=created&direction=asc&per_page=100&page=3"
    );
    assert_eq!(
        Page::CheckRuns("abc", 1).path(&github),
        "/repos/eva/notes/commits/abc/check-runs?per_page=100&page=1"
    );
    assert_eq!(
        Page::Issues(2).path(&forgejo),
        "/repos/eva/notes/issues?state=all&type=issues&sort=oldest&limit=50&page=2"
    );
    assert_eq!(
        Page::number_in("https://api.github.com/repos/a/b/issues/12"),
        Some(12)
    );
}
