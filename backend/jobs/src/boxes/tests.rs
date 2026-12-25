use super::*;

#[test]
fn only_labelled_nodes_are_boxes_and_a_drained_one_is_not_ready() {
    let node = |label: &str, availability: &str| {
        serde_json::json!({
            "Status": { "State": "ready" },
            "Spec": { "Availability": availability },
            "Description": {
                "Hostname": "loft",
                "Resources": { "NanoCPUs": 4_000_000_000_u64, "MemoryBytes": 8_u64 << 30 },
                "Engine": { "Labels": { label: "loft-1" } },
            },
        })
    };
    let nodes = serde_json::json!([
        node("losos.node", "active"),
        node("another", "active"),
        node("losos.node", "drain"),
    ]);
    let taking = JobBox {
        node: "loft-1".into(),
        name: "loft".into(),
        ready: true,
        vcpus: 4,
        memory_mib: 8192,
    };
    let drained = JobBox {
        ready: false,
        ..taking.clone()
    };
    assert_eq!(JobBox::read(&nodes), [taking, drained]);
}
