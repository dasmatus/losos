//! Varlink's framing.

use super::sample::Sample;
use crate::{Instance, Lan, Present, Varlink, VarlinkReply};
use serde_json::{json, Value};
use std::string::ToString;

#[test]
fn a_varlink_call_is_json_and_a_nul() {
    let bytes = Varlink::call(
        "io.systemd.Resolve.BrowseServices",
        &Present::browse_parameters(),
        true,
    );
    assert_eq!(bytes.last(), Some(&0));
    assert!(!bytes[..bytes.len() - 1].contains(&0));
    let call: Value = serde_json::from_slice(&bytes[..bytes.len() - 1]).unwrap();
    assert_eq!(call["method"], "io.systemd.Resolve.BrowseServices");
    assert_eq!(
        call["parameters"],
        json!({"domain": "local", "type": "_losos-edge._tcp", "ifindex": 0, "flags": 0})
    );
    assert_eq!(call["more"], true);

    let instance = Instance::build()
        .name("edge demo".into())
        .service_type(Lan::ServiceType.as_str().into())
        .domain("local".into())
        .ifindex(2)
        .done();
    let once = Varlink::call(
        "io.systemd.Resolve.ResolveService",
        &instance.resolve_parameters(),
        false,
    );
    let call: Value = serde_json::from_slice(&once[..once.len() - 1]).unwrap();
    assert!(call.get("more").is_none());
    assert_eq!(
        call["parameters"],
        json!({"name": "edge demo", "type": "_losos-edge._tcp", "domain": "local",
               "ifindex": 2, "family": 0, "flags": 0})
    );
}

#[test]
fn varlink_replies_errors_and_garbage() {
    let reply = VarlinkReply::parse(Sample::BrowseReply.as_str().as_bytes()).unwrap();
    assert!(reply.continues());
    assert_eq!(reply.parameters()["browserServiceData"][1]["family"], 2);
    let last = VarlinkReply::parse(br#"{"parameters":{"a":1}}"#).unwrap();
    assert!(!last.continues());
    // sd-varlink leaves an empty parameters object out of the message.
    let empty = VarlinkReply::parse(br#"{"continues":true}"#).unwrap();
    assert_eq!(*empty.parameters(), Value::Null);
    assert_eq!(
        VarlinkReply::parse(br#"{"error":"io.systemd.Resolve.NoSuchResourceRecord"}"#),
        Err("io.systemd.Resolve.NoSuchResourceRecord".to_string())
    );
    assert_eq!(
        VarlinkReply::parse(
            br#"{"error":"org.varlink.service.InvalidParameter","parameters":{"parameter":"type"}}"#
        ),
        Err(r#"org.varlink.service.InvalidParameter {"parameter":"type"}"#.to_string())
    );
    assert!(VarlinkReply::parse(b"not json").is_err());
    assert!(VarlinkReply::parse(b"[1]").is_err());
}
