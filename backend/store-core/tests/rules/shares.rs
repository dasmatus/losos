//! A signed link's record.

use losos_store_core::{NewShare, ShareMode, ShareRequest, StoreItem};

fn share(expires_at: Option<&str>) -> losos_store_core::StoreShare {
    let request = ShareRequest::build()
        .item_id("tag-skill:find".into())
        .mode(ShareMode::Link)
        .repo_url(None)
        .expires_at(expires_at.map(str::to_string))
        .done();
    NewShare::build()
        .token("0a".repeat(24))
        .item(StoreItem::config("tag-skill:find"))
        .request(&request)
        .created_at("2026-01-01T00:00:00Z".into())
        .done()
        .record()
}

#[test]
fn a_link_carries_the_signature_of_its_item_and_time() {
    let one = share(Some("2030-01-01T00:00:00Z"));
    let signature = one.signature().clone().unwrap();
    assert_eq!(
        signature,
        "sha256:b02e08457e2a626bfd4eb7d1add7945057e582a5823fdb3b87f394b60d761af0"
    );
    assert_eq!(
        *one.url(),
        Some(format!("/api/store/share/{}#{signature}", one.token()))
    );
    assert_ne!(*share(None).signature(), *one.signature());
}

#[test]
fn a_share_is_over_when_its_time_is() {
    assert!(share(Some("2030-01-01T00:00:00Z"))
        .unexpired(|_| true)
        .is_err());
    assert!(share(Some("2030-01-01T00:00:00Z"))
        .unexpired(|_| false)
        .is_ok());
    assert!(share(None).unexpired(|_| true).is_ok());
}
