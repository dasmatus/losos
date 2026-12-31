//! The Store's services without a script: their categories and who sees them.

use super::open;
use crate::tests::*;

#[test]
fn a_category_shows_its_services_and_names_what_did_not_load() {
    let page = html(&open(&mut Fake::shop(), "view=media"));
    no_script(&page);
    assert!(page.contains("data-view=\"media\""));
    assert!(page.contains("data-item-id=\"svc:jellyfin\""));
    assert!(!page.contains("data-item-id=\"svc:n8n\""));
    assert!(page.contains("data-testid=\"store-unread\""));
    assert!(page.contains("href=\"/basic/apps?view=media&amp;again=1\""));
    assert!(page.contains("href=\"https://awesome-selfhosted.net\""));
}

#[test]
fn the_services_stand_under_a_heading_per_category() {
    let page = html(&open(&mut Fake::shop(), "view=services"));
    let at = |text: &str| page.find(text).unwrap_or_else(|| panic!("no {text}"));
    let order = [
        at("data-group=\"media\""),
        at("data-item-id=\"svc:jellyfin\""),
        at("data-group=\"automation\""),
        at("data-item-id=\"svc:n8n\""),
    ];
    assert!(order.is_sorted(), "{order:?}");
    assert!(!page.contains("data-group=\"other\""), "no empty heading");
}

#[test]
fn an_author_is_a_link_to_their_account() {
    let page = html(&open(&mut Fake::shop(), "view=services"));
    assert!(page.contains("href=\"https://github.com/jellyfin\""));
    let links = page.matches("data-testid=\"store-author\"").count();
    assert_eq!(links, 1, "no link without an address");
}

#[test]
fn a_member_sees_no_services() {
    let mut f = Fake::shop();
    f.set(
        "/api/me",
        json!({"name": "eva", "displayName": "Eva", "admin": false, "standalone": true, "sections": ["apps"]}),
    );
    let page = html(&open(&mut f, "view=services"));
    assert!(page.contains("data-view=\"all\""));
    assert!(!page.contains("svc:jellyfin"));
    assert!(!page.contains("view=media"));
    assert!(page.contains("view=mcp"));
}
