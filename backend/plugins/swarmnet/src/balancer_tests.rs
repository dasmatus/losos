use super::Balancer;
use crate::network::{Network, Service};
use std::net::Ipv4Addr;

fn network(ingress: bool, tasks: &[u8]) -> Network {
    Network {
        id: "abcdefghijkl".into(),
        name: "plain".into(),
        ingress,
        boxes: vec![],
        services: vec![Service {
            name: "web".into(),
            vip: Ipv4Addr::new(10, 0, 1, 2),
            mark: 256,
            tasks: tasks.iter().map(|n| Ipv4Addr::new(10, 0, 1, *n)).collect(),
        }],
    }
}

#[test]
fn a_service_address_goes_to_its_tasks_in_turn() {
    let rules = Balancer(&network(false, &[3, 4])).render();
    assert!(
        rules.contains(
            "    ip daddr 10.0.1.2 dnat to numgen inc mod 2 map { 0 : 10.0.1.3, 1 : 10.0.1.4 }\n"
        ),
        "{rules}"
    );
    assert!(rules.contains("ct status dnat masquerade"));
}

#[test]
fn a_published_port_is_known_by_its_mark() {
    let rules = Balancer(&network(true, &[3])).render();
    assert!(
        rules.contains("meta mark 256 dnat to 10.0.1.3\n"),
        "{rules}"
    );
}

#[test]
fn a_service_with_no_task_gets_no_rule_but_the_old_table_goes() {
    let rules = Balancer(&network(false, &[])).render();
    assert!(!rules.contains("dnat to"), "{rules}");
    assert!(rules.starts_with("table ip losos_lb\ndelete table ip losos_lb\n"));
}
