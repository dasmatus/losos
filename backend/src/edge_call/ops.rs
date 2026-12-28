//! Every operation of the market relay reaches its route through the edge's
//! schema. A key the schema does not know is refused there, and the box
//! would then ask the old route each time without anyone noticing.

use std::collections::BTreeSet;

use serde_json::json;

use super::recorder::Recorder;
use crate::market::Op;
use samples::Samples;

mod samples;

impl Samples {
    fn every() -> Vec<Op> {
        let mut every = [Self::plain(), Self::escrow()].concat();
        for all in [true, false] {
            every.extend([Self::trades(all), Self::goods(all), Self::models(all)].concat());
        }
        every
    }
}

/// The variants of the enum declared as `name` in `source`.
fn variants<'a>(source: &'a str, name: &str) -> BTreeSet<&'a str> {
    let start = format!("pub enum {name} {{\n");
    let body = source.split_once(&start).unwrap().1;
    let body = body.split_once("\n}\n").unwrap().0;
    body.lines()
        .filter_map(|line| line.strip_prefix("    "))
        .filter(|line| line.starts_with(|first: char| first.is_ascii_uppercase()))
        .map(|line| line.split([' ', ',', '(']).next().unwrap())
        .collect()
}

#[test]
fn the_samples_hold_every_operation() {
    let every: Vec<String> = Samples::every()
        .iter()
        .map(|op| format!("{op:?}"))
        .collect();
    let first = |text: &str| text.split([' ', '(']).next().unwrap().to_string();
    let ops: BTreeSet<String> = every.iter().map(|text| first(text)).collect();
    let jobs: BTreeSet<String> = every
        .iter()
        .filter_map(|text| text.strip_prefix("Compute("))
        .map(|text| first(text.trim_end_matches(')')))
        .collect();
    let declared = |source, name| -> BTreeSet<String> {
        let names = variants(source, name);
        names.into_iter().map(str::to_string).collect()
    };
    assert_eq!(
        ops,
        declared(include_str!("../../market-core/src/op.rs"), "Op")
    );
    let compute = include_str!("../../market-core/src/compute.rs");
    assert_eq!(jobs, declared(compute, "Compute"));
}

#[tokio::test]
async fn every_operation_reaches_its_route_through_the_schema() {
    let mut kept = Vec::new();
    for op in Samples::every() {
        let (method, path) = op.route();
        let body = op.body("mattbox", "secret-token");
        let body = body.map(|text| serde_json::from_str(&text).unwrap());
        if Recorder::kept(method, path) {
            kept.push(path);
        } else {
            Recorder::takes(method, path, body).await;
        }
    }
    assert_eq!(kept, ["/market/llm/chat"; 2]);
}

#[tokio::test]
#[should_panic(expected = "POST /market/orders was refused")]
async fn a_key_the_schema_lacks_fails_the_check() {
    let body = json!({ "listing_id": "lst_1", "quantity": 1, "colour": "red" });
    Recorder::takes("POST", "/market/orders", Some(body)).await;
}

#[tokio::test]
#[should_panic(expected = "POST /market/account")]
async fn a_key_the_request_leaves_out_fails_the_check() {
    let body = json!({ "colour": "red" });
    Recorder::takes("POST", "/market/account", Some(body)).await;
}
