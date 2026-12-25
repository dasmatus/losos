//! The repository list.

use alloc::{format, vec::Vec};

use serde_json::{json, Value};

use crate::pins::{PinLimit, RepoRows};

#[test]
fn rows_are_sorted_filtered_and_well_named() {
    let owner = json!({"login": "notshared"});
    let doc = json!([
        {"name": "Site", "owner": owner, "description": "The Web"},
        {"name": "config", "owner": owner, "private": true},
        {"name": "../up", "owner": owner},
        {"name": "nobody"},
    ]);
    let names = |query| -> Vec<Value> {
        RepoRows::read(&doc, query)
            .into_iter()
            .map(|row| row["name"].clone())
            .collect()
    };
    assert_eq!(names(None), ["config", "Site"]);
    assert_eq!(names(Some("WEB")), ["Site"]);
    assert_eq!(RepoRows::read(&doc, None)[0]["private"], true);
    assert_eq!(RepoRows::read(&json!({}), None), [] as [Value; 0]);
}

#[test]
fn one_page_is_read() {
    let doc: Vec<Value> = (0..60)
        .map(|number| json!({"name": format!("r{number}"), "owner": {"login": "eva"}}))
        .collect();
    assert_eq!(
        RepoRows::read(&json!(doc), None).len(),
        PinLimit::Repos.size()
    );
}
