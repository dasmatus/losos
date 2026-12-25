use super::*;
use crate::repos::Sample;

#[test]
fn a_repository_is_shown_with_its_addresses_and_rights() {
    let repo = Sample::repo("matus", "garden");
    let origin = Origin {
        scheme: "https",
        host: "mattbox.local",
        base: "/repos",
    };
    let doc = RepoView {
        repo: &repo,
        permission: Permission::Write,
        empty: true,
        ai_review: false,
        chat_via: None,
        base: origin.base,
        clone_url: origin.clone_url(&repo),
    }
    .json();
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
