use super::*;
use crate::repos::sample::Sample;

#[test]
fn a_repository_is_shown_with_its_addresses_and_rights() {
    let repo = Sample::repo("matus", "garden");
    let origin = Origin::new("https", "mattbox.local", "/repos");
    let doc = RepoView::new(&repo, Permission::Write, origin)
        .with_empty(true)
        .json();
    assert_eq!(doc["empty"], true);
    assert_eq!(doc["full_name"], "matus/garden");
    assert_eq!(doc["html_url"], "/repos/matus/garden");
    assert_eq!(
        doc["clone_url"],
        "https://mattbox.local/repos/matus/garden.git"
    );
    assert_eq!(doc["visibility"], "private");
    assert_eq!(doc["permission"], "write");
    assert_eq!(doc["permissions"]["admin"], false);
    assert_eq!(doc["permissions"]["push"], true);
    assert_eq!(doc["fork"], false);
}
