use super::Listed;
use crate::import::Site;
use alloc::string::ToString;
use serde_json::json;

#[test]
fn each_site_says_differently_that_there_is_more() {
    let short = json!([{ "iid": 1 }, { "iid": 2 }]).to_string();
    let read = |site, body: &str| -> (usize, bool) {
        let listed: Listed<serde_json::Value> = Listed::read(site, body.as_bytes()).unwrap();
        let more = listed.more();
        (listed.into_entries().len(), more)
    };
    assert_eq!(read(Site::Github, &short), (2, false));
    assert_eq!(read(Site::Gitlab, &short), (2, false));
    assert_eq!(read(Site::Forgejo, &short), (2, true));
    assert_eq!(read(Site::Forgejo, "[]"), (0, false));
    let values = json!({ "values": [{}], "next": "https://x" }).to_string();
    assert_eq!(read(Site::Bitbucket, &values), (1, true));
    let values = json!({ "values": [{}] }).to_string();
    assert_eq!(read(Site::Bitbucket, &values), (1, false));
    assert!(Listed::<()>::read(Site::Github, b"{\"message\":\"no\"}").is_none());
}
