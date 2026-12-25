//! Links that share an install.

use super::share_request;
use losos_ctl::fake::FakeLosos;
use losos_ctl::store;
use losos_ctl::store::Forbidden;
use serde_json::json;

#[test]
fn sharing_creates_reads_lists_and_removes_one_token() {
    let mut fake = FakeLosos::new();
    let git = share_request(&json!({
        "itemId": "tag-skill:find", "mode": "git",
        "repoUrl": "git@github.com:me/private.git"
    }));
    let link = share_request(&json!({
        "itemId": "tag-assistant:main", "mode": "link",
        "expiresAt": "2030-01-01T00:00:00Z"
    }));

    let git_share = store::cmd_share(&mut fake, &git, true).unwrap();
    let link_share = store::cmd_share(&mut fake, &link, true).unwrap();
    assert_ne!(*git_share.token(), *link_share.token());
    assert_eq!(
        git_share.repo_url().as_deref(),
        Some("git@github.com:me/private.git")
    );
    assert!(git_share.url().is_none() && git_share.signature().is_none());
    assert!(link_share
        .url()
        .as_deref()
        .unwrap()
        .contains(link_share.token()));
    assert!(link_share
        .signature()
        .as_deref()
        .unwrap()
        .starts_with("sha256:"));

    assert_eq!(
        store::get_share(&mut fake, link_share.token()).unwrap(),
        link_share
    );
    let list = store::shares(&mut fake).unwrap();
    assert_eq!(list.total(), 2);
    assert_eq!(list.shares().len(), 2);

    let removed = store::remove_share(&mut fake, git_share.token(), true).unwrap();
    assert_eq!(*removed.id(), *git_share.token());
    assert_eq!(store::shares(&mut fake).unwrap().total(), 1);
    assert!(store::get_share(&mut fake, git_share.token()).is_err());
}

#[test]
fn an_expired_signed_link_cannot_be_read() {
    let mut fake = FakeLosos::new();
    fake.set_clock(
        u64::try_from(
            chrono::DateTime::parse_from_rfc3339("2031-01-01T00:00:00Z")
                .unwrap()
                .timestamp(),
        )
        .unwrap(),
    );
    let request = share_request(&json!({
        "itemId": "tag-skill:find", "mode": "link",
        "expiresAt": "2030-01-01T00:00:00Z"
    }));
    let share = store::cmd_share(&mut fake, &request, true).unwrap();
    assert!(store::get_share(&mut fake, share.token()).is_err());
}

#[test]
fn sharing_needs_an_administrator() {
    let mut fake = FakeLosos::new();
    let request = share_request(&json!({
        "itemId": "tag-assistant:main", "mode": "link"
    }));
    let refused = store::cmd_share(&mut fake, &request, false);
    assert!(refused.is_err(), "an ordinary user must not share");
    assert!(refused.unwrap_err().downcast_ref::<Forbidden>().is_some());
    assert_eq!(
        *fake.store().shares(),
        [] as [losos_ctl::store::StoreShare; 0]
    );

    let share = store::cmd_share(&mut fake, &request, true).unwrap();
    let kept = store::remove_share(&mut fake, share.token(), false);
    assert!(kept.is_err(), "an ordinary user must not revoke a share");
    assert!(kept.unwrap_err().downcast_ref::<Forbidden>().is_some());
    assert_eq!(fake.store().shares().len(), 1);
}
