//! A page of a mailbox, or of a search in it.

use alloc::{collections::BTreeMap, string::String, vec, vec::Vec};

use serde::Serialize;
use serde_json::{json, Value};

use crate::fields::Fields;
use crate::{Answers, Limit, Refused, Summary};

/// A page of a mailbox.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(messages, total), take(messages))]
pub struct Page {
    messages: Vec<Summary>,
    position: usize,
    total: Option<u64>,
}

impl Page {
    /// The call that reads the summaries of what the query `q` found.
    pub(crate) fn found_call(account: &str) -> Value {
        json!(["Email/get", {
            "accountId": account,
            "#ids": { "resultOf": "q", "name": "Email/query", "path": "/ids" },
            "properties": Summary::props(),
        }, "g"])
    }

    #[must_use]
    pub fn calls(account: &str, mailbox: &str, query: Option<&str>, position: usize) -> Vec<Value> {
        let mut filter = json!({ "inMailbox": mailbox });
        if let Some(q) = query.map(str::trim).filter(|q| !q.is_empty()) {
            filter = json!({ "operator": "AND", "conditions": [filter, { "text": q }] });
        }
        vec![
            json!(["Email/query", {
                "accountId": account,
                "filter": filter,
                "sort": [{ "property": "receivedAt", "isAscending": false }],
                "position": position,
                "limit": Limit::Page.value(),
                "calculateTotal": true,
            }, "q"]),
            Page::found_call(account),
        ]
    }

    /// # Errors
    /// When the server refused, or answered something else.
    pub fn read(resp: &Value, position: usize) -> Result<Page, Refused> {
        let query = Answers::new(resp).of("Email/query", "q")?;
        let order: Vec<&str> = Fields::new(query)
            .list("ids")
            .map_or_default(|a| a.iter().filter_map(Value::as_str).collect());
        let got: BTreeMap<String, Summary> = Fields::new(Answers::new(resp).of("Email/get", "g")?)
            .list("list")
            .map_or_default(|a| {
                a.iter()
                    .filter_map(Summary::read)
                    .map(|s| (s.id().clone(), s))
                    .collect()
            });
        Ok(Page {
            // The query's order, which Email/get does not promise to keep.
            messages: order
                .iter()
                .filter_map(|id| got.get(*id).cloned())
                .collect(),
            position,
            total: Fields::new(query).number("total"),
        })
    }
}
