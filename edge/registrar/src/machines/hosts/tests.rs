use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::Hosts;
use crate::window::ComputeWindow;

fn enrolled(boxes: &[(&str, Option<&str>)]) -> BTreeMap<String, ComputeWindow> {
    let window = |node_id: Option<&str>| {
        ComputeWindow::build()
            .share_compute(true)
            .window_start("23:00".into())
            .window_end("07:00".into())
            .tz("UTC".into())
            .host_vms(true)
            .host_storage(true)
            .node_id(node_id.map(str::to_string))
            .done()
    };
    let rows = boxes.iter();
    rows.map(|(name, id)| ((*name).to_string(), window(*id)))
        .collect()
}

fn node(id: &str, says: &str, labels: &Value) -> Value {
    json!({
        "ID": id,
        "Spec": { "Labels": labels },
        "Description": { "Engine": { "Labels": { "losos.node": says } } },
    })
}

#[test]
fn a_node_is_the_box_that_gave_its_id_and_carries_its_name() {
    let boxes = enrolled(&[("a", Some("n1")), ("thief", Some("n1")), ("old", None)]);
    let hosts = Hosts(&boxes);
    let owner = |id, says| hosts.owner(&node(id, says, &json!({}))).map(str::to_string);
    assert_eq!(owner("n1", "a").as_deref(), Some("a"));
    // A box that takes another's name on its own node, one that gave another
    // box's node as its own, one that gave none, and a stranger.
    assert_eq!(owner("n2", "a"), None);
    assert_eq!(owner("n2", "thief"), None);
    assert_eq!(owner("n3", "old"), None);
    assert_eq!(owner("n4", "nobody"), None);
}

#[test]
fn only_labels_that_are_wrong_are_written() {
    let boxes = enrolled(&[("a", Some("n2"))]);
    let mine = json!({ "losos.appliance": "a" });
    // "a" joined again as n2; n1 is what is left of it, n3 is the edge.
    let nodes = [
        node("n1", "a", &mine),
        node("n2", "a", &json!({})),
        node("n3", "", &Value::Null),
    ];
    let hosts = Hosts(&boxes);
    let wrong = hosts.wrong(&nodes);
    assert_eq!(wrong, [(&nodes[0], None), (&nodes[1], Some("a"))]);
    assert_eq!(hosts.wrong(&[node("n2", "a", &mine)]), []);
}
