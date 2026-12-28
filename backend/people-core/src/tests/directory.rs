//! What a joined computer's token opens, and what it reads.

use alloc::string::ToString;
use alloc::vec;

use crate::directory::Joined;
use crate::directory_token::DirectoryRoute;
use crate::person::Listed;

#[test]
fn only_the_people_list_is_reachable() {
    assert!(DirectoryRoute::allows("GET", DirectoryRoute::People.path()));
    assert!(!DirectoryRoute::allows(
        "POST",
        DirectoryRoute::People.path()
    ));
    assert!(!DirectoryRoute::allows("GET", "/api/people"));
    assert!(!DirectoryRoute::allows("GET", "/api/directory/people/x"));
    assert!(DirectoryRoute::allows(
        "POST",
        DirectoryRoute::JobsClaim.path()
    ));
    assert!(DirectoryRoute::allows(
        "POST",
        DirectoryRoute::JobsReport.path()
    ));
    assert!(!DirectoryRoute::allows(
        "GET",
        DirectoryRoute::JobsClaim.path()
    ));
    assert!(!DirectoryRoute::allows("POST", "/api/ci/runs/1/cancel"));
}

#[test]
fn the_list_carries_no_password_hash() {
    let list = Joined::people(&[Listed::build()
        .name("ada".into())
        .display_name("Ada Lovelace".into())
        .email("ada@example.com".into())
        .groups(vec!["losos-admins".into()])
        .disabled(false)
        .done()]);
    assert_eq!(list["people"][0]["displayName"], "Ada Lovelace");
    assert!(!list.to_string().contains("password"));
}
