use super::{Ask, Compute};
use crate::market::Op;
use serde_json::{json, Value};

fn rent(vcpu: u32) -> Op {
    let ask = Ask {
        image: "alpine@sha256:0".into(),
        vcpu,
        memory_mib: 512,
        max_seconds: 60,
        command: vec!["true".into()],
    };
    Op::Compute(Compute::Rent { ask, paid: true })
}

#[test]
fn a_rent_says_what_the_edge_reads() {
    let op = rent(1);
    assert!(op.validate().is_ok());
    let sent: Value = serde_json::from_str(&op.body("box", "tok").unwrap()).unwrap();
    assert_eq!(
        sent,
        json!({
            "appliance_id": "box", "token": "tok", "image": "alpine@sha256:0",
            "vcpu": 1, "memoryMib": 512, "maxSeconds": 60, "command": ["true"],
            "paid": true,
        })
    );
    assert!(rent(0).validate().is_err());
}

#[test]
fn a_job_is_named_by_its_id_alone() {
    let logs = |job: &str| Op::Compute(Compute::Logs { job: job.into() }).validate();
    assert!(logs("rent-0a1b").is_ok());
    assert!(logs("").is_err());
    assert!(logs("../rent").is_err());
}
