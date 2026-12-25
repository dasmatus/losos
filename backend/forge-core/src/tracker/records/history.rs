//! What was said and done on an issue, and who hears of it.

use alloc::string::String;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    id: i64,
    author: String,
    body: String,
    created: String,
    updated: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(kind), take(kind), build)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    id: i64,
    actor: String,
    kind: String,
    detail: Value,
    created: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
#[serde(rename_all = "camelCase")]
pub struct Relation {
    id: i64,
    /// `blocks`, `blocked_by`, `relates`, `duplicates` or `duplicated_by`,
    /// as seen from the issue it is listed on.
    kind: String,
    other_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(kind, owner, repo, target), build)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    id: i64,
    kind: String,
    owner: String,
    repo: String,
    target: String,
    title: String,
    actor: String,
    closes: bool,
    created: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(id, name, query, layout, group_by, shared), build)]
#[serde(rename_all = "camelCase")]
pub struct View {
    id: i64,
    owner: String,
    name: String,
    query: Value,
    layout: String,
    group_by: String,
    shared: bool,
    created: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(ticket_id, kind), build)]
#[serde(rename_all = "camelCase")]
pub struct InboxItem {
    id: i64,
    ticket_id: i64,
    kind: String,
    actor: String,
    detail: Value,
    created: String,
    read: bool,
}
