//! What was said and done on an issue, and who hears of it.

use alloc::string::String;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: i64,
    pub author: String,
    pub body: String,
    pub created: String,
    pub updated: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub id: i64,
    pub actor: String,
    pub kind: String,
    pub detail: Value,
    pub created: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Relation {
    pub id: i64,
    /// `blocks`, `blocked_by`, `relates`, `duplicates` or `duplicated_by`,
    /// as seen from the issue it is listed on.
    pub kind: String,
    pub other_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub id: i64,
    pub kind: String,
    pub owner: String,
    pub repo: String,
    pub target: String,
    pub title: String,
    pub actor: String,
    pub closes: bool,
    pub created: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub id: i64,
    pub owner: String,
    pub name: String,
    pub query: Value,
    pub layout: String,
    pub group_by: String,
    pub shared: bool,
    pub created: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxItem {
    pub id: i64,
    pub ticket_id: i64,
    pub kind: String,
    pub actor: String,
    pub detail: Value,
    pub created: String,
    pub read: bool,
}
