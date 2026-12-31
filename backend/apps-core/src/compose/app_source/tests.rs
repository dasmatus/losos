//! A Compose file checked before it is kept, in an app and in a service.

use super::AppSource;
use crate::apps::ShapeCtx;
use crate::RunAs;
use alloc::{string::String, vec, vec::Vec};
use serde_json::{json, Value};

fn ctx(service: Option<&str>) -> ShapeCtx {
    ShapeCtx::build()
        .release("ins-1".into())
        .run_as(RunAs::Notshared)
        .reserved(vec![8082])
        .taken(vec![(9000, "other".into())])
        .service(service.map(String::from))
        .done()
}

fn source(files: &[(&str, &str)]) -> AppSource {
    let files = files
        .iter()
        .map(|(path, text)| ((*path).into(), (*text).into()));
    AppSource::new("services: {}\n".into(), files.collect())
}

#[test]
fn a_revision_names_the_text_and_every_file() {
    let one = source(&[("a", "1"), ("b", "2")]);
    assert_eq!(one.revision(), source(&[("b", "2"), ("a", "1")]).revision());
    assert_ne!(one.revision(), source(&[("a", "1"), ("b", "3")]).revision());
    assert_ne!(one.revision(), source(&[("a", "1")]).revision());
    assert_eq!(one.view()["files"]["b"], "2");
}

#[test]
fn the_check_says_what_the_start_would_refuse() {
    let refused = |doc: Value, files: &[(&str, &str)]| {
        let why = source(files).check(doc, &ctx(None)).unwrap_err();
        why.value().clone()
    };
    let web = |more: Value| {
        let mut service = json!({ "image": "a" });
        for (key, value) in more.as_object().unwrap() {
            service[key] = value.clone();
        }
        json!({ "services": { "web": service } })
    };
    assert!(refused(web(json!({ "privileged": true })), &[]).contains("privileged"));
    assert!(refused(web(json!({ "ports": [8082] })), &[]).contains("keeps for itself"));
    assert!(refused(web(json!({ "ports": [9000] })), &[]).contains("other"));
    // The stack's own rules, which only its making meets.
    let empty = json!({
        "services": { "web": { "image": "a", "secrets": ["pw"] } },
        "secrets": { "pw": { "file": "./pw" } },
    });
    assert!(refused(empty, &[("pw", "")]).contains("empty file"));
    let fine = web(json!({ "ports": ["8080:8080"] }));
    assert_eq!(source(&[]).check(fine, &ctx(None)), Ok(Some(8080)));
}

#[test]
fn a_store_service_keeps_its_user_and_its_one_data_folder() {
    let doc = json!({
        "services": { "db": {
            "image": "postgres:17", "user": 70, "privileged": null,
            "volumes": ["data:/data", "extra:/extra"],
        }},
        "volumes": { "data": {}, "extra": {} },
    });
    let mut plain = doc.clone();
    plain["services"]["db"]
        .as_object_mut()
        .unwrap()
        .remove("privileged");
    let home = ctx(Some("/home/notshared/data/store/ins-1"));
    assert!(source(&[]).check(doc, &home).is_err());
    let shaped = crate::compose::Project::shape(plain, &home, &[] as &[String]).unwrap();
    let service = &shaped.compose()["services"]["db"];
    assert_eq!(service["user"], "70");
    assert_eq!(service["cap_drop"], json!(["ALL"]));
    assert_eq!(service["labels"], json!({ "losos.store.id": "ins-1" }));
    let folders: Vec<_> = service["volumes"].as_array().unwrap().iter().collect();
    assert_eq!(folders[0]["source"], "/home/notshared/data/store/ins-1");
    assert_eq!(
        folders[1]["source"],
        "/home/notshared/data/store/ins-1/extra"
    );
    assert_eq!(home.place().name(), "store-ins-1");
}
