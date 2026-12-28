//! Folders and their pages.

use super::answer::Answer;
use crate::{Folders, Page};
use serde_json::json;
use std::vec::Vec;

#[test]
fn folders_come_inbox_first_and_bin_last() {
    let boxes = Folders::read(&Answer::folders()).unwrap();
    let names: Vec<_> = boxes.value().iter().map(|b| b.name().as_str()).collect();
    assert_eq!(
        names,
        [
            "Inbox",
            "Drafts",
            "Sent Items",
            "2026",
            "Receipts",
            "Junk Mail",
            "Deleted Items"
        ]
    );
    assert_eq!(boxes.value()[0].unread(), 2);
    // The page draws the tree from each folder's parent.
    assert_eq!(boxes.value()[3].parent_id().as_deref(), Some("z"));
    assert_eq!(*boxes.value()[4].parent_id(), None);
    assert_eq!(
        serde_json::to_value(&boxes.value()[3]).unwrap()["parentId"],
        json!("z")
    );
    assert_eq!(boxes.with_role("sent"), Some("e"));
}

#[test]
fn a_page_keeps_the_query_order_and_reads_keywords() {
    let resp = json!({ "methodResponses": [
        ["Email/query", { "ids": ["m2", "m1"], "total": 2 }, "q"],
        ["Email/get", { "list": [
            { "id": "m1", "threadId": "t1", "subject": "Old", "from": [{ "name": null, "email": "a@x.org" }],
              "to": [], "receivedAt": "2026-10-20T10:00:00Z", "preview": "p1", "keywords": { "$seen": true },
              "hasAttachment": false },
            { "id": "m2", "threadId": "t2", "subject": "New", "from": [{ "name": "Eva", "email": "eva@x.org" }],
              "to": [], "receivedAt": "2026-10-21T10:00:00Z", "preview": "p2", "keywords": { "$flagged": true },
              "hasAttachment": true },
        ]}, "g"],
    ]});
    let page = Page::read(&resp, 0).unwrap();
    assert_eq!(page.total(), Some(2));
    assert_eq!(*page.messages()[0].subject(), "New");
    assert!(
        !page.messages()[0].seen()
            && page.messages()[0].flagged()
            && page.messages()[0].has_attachment()
    );
    assert_eq!(page.messages()[0].from()[0].name().as_deref(), Some("Eva"));
    assert!(page.messages()[1].seen());
    assert_eq!(*page.messages()[1].from()[0].name(), None);
}

#[test]
fn a_search_narrows_the_folder_rather_than_replacing_it() {
    let calls = Page::calls("c", "a", Some(" invoice "), 50);
    assert_eq!(calls[0][1]["position"], 50);
    assert_eq!(
        calls[0][1]["filter"],
        json!({ "operator": "AND", "conditions": [{ "inMailbox": "a" }, { "text": "invoice" }] })
    );
    assert_eq!(
        Page::calls("c", "a", Some("  "), 0)[0][1]["filter"],
        json!({ "inMailbox": "a" })
    );
    assert_eq!(calls[1][1]["#ids"]["resultOf"], "q");
}
