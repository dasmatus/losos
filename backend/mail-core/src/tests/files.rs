//! Files a person attaches.

use crate::{Address, Draft, Limit, Prepared, Request, Response, Upload, Written};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::{json, Value};
use std::{format, string::String, vec, vec::Vec};

#[test]
fn attachments_arrive_as_base64_and_are_kept_to_what_a_header_takes() {
    let d = Draft::parse(&json!({
        "to": "eva@mattbox.home.arpa",
        "attachments": [
            { "name": "plan \"v2\"/../x.docx", "type": "application/vnd.openxmlformats-officedocument.wordprocessingml.document", "data": "UEsDBA==" },
            { "name": "", "type": "text/plain; charset=utf-8\r\nX: y", "data": "aGk=" },
        ],
    }))
    .unwrap();
    assert_eq!(d.files.len(), 2);
    assert_eq!(d.files[0].name, "plan v2..x.docx");
    assert_eq!(d.files[0].data, b"PK\x03\x04");
    assert_eq!(d.files[1].name, "attachment");
    assert_eq!(d.files[1].kind, "text/plain");
    assert_eq!(
        Upload::clean_type("image/png\r\nBcc: x"),
        "application/octet-stream"
    );
    assert!(!format!("{:?}", d.files[1]).contains("hi"));

    let none = Draft::parse(&json!({ "to": "a@b.org", "attachments": null })).unwrap();
    assert_eq!(none.files.len(), 0);

    let r = Draft::parse(&json!({ "to": "a@b.org", "attachments": [{ "data": "not base64!" }] }))
        .unwrap_err();
    assert_eq!(r.status, 400);
    let many: Vec<Value> = (0..21).map(|_| json!({ "data": "" })).collect();
    assert_eq!(
        Draft::parse(&json!({ "to": "a@b.org", "attachments": many }))
            .unwrap_err()
            .status,
        400
    );
    let big = STANDARD.encode(vec![0u8; Limit::AttachmentBytes.value() / 2 + 1]);
    let r = Draft::parse(
        &json!({ "to": "a@b.org", "attachments": [{ "data": big }, { "data": big }] }),
    )
    .unwrap_err();
    assert_eq!(r.status, 413);
}

#[test]
fn an_attached_blob_goes_into_the_message_as_an_attachment() {
    let file = Upload {
        name: "plan.docx".into(),
        kind: "application/octet-stream".into(),
        data: vec![1, 2, 3],
    };
    let resp = Response {
        status: 201,
        content_type: "application/json".into(),
        body: br#"{"accountId":"c","blobId":"b9","type":"application/octet-stream","size":3}"#
            .to_vec(),
    };
    let a = file.attached(&resp).unwrap();
    assert_eq!((a.blob_id.as_str(), a.size), ("b9", 3));
    let bad = Response {
        status: 400,
        content_type: String::new(),
        body: Vec::new(),
    };
    assert!(file.attached(&bad).is_err());

    let prep = Prepared {
        identity: Some("i".into()),
        drafts: "d".into(),
        sent: "e".into(),
        message_id: vec![],
        references: vec![],
    };
    let from = Address {
        name: None,
        email: "matus@mattbox.home.arpa".into(),
    };
    let draft = Draft {
        to: vec!["eva@mattbox.home.arpa".into()],
        attached: vec![a],
        ..Draft::default()
    };
    let written = |draft: &Draft| {
        Written {
            from: &from,
            draft,
            autocrypt: None,
        }
        .calls("c", &prep)
    };
    let calls = written(&draft);
    assert_eq!(
        calls[0][1]["create"]["draft"]["attachments"],
        json!([{ "blobId": "b9", "type": "application/octet-stream", "name": "plan.docx", "disposition": "attachment" }])
    );
    let plain = written(&Draft {
        attached: vec![],
        ..draft
    });
    assert!(plain[0][1]["create"]["draft"].get("attachments").is_none());

    let req = Request {
        method: "POST",
        path: "/jmap/upload/c/".into(),
        user: "u".into(),
        secret: "s".into(),
        body: Some(vec![1]),
        content_type: Some("image/png".into()),
    };
    let text = String::from_utf8_lossy(&req.to_bytes("h")).into_owned();
    assert!(text.contains("Content-Type: image/png\r\n"));
}
