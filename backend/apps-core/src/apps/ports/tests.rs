//! Which front port an app gets.

use super::Config;
use crate::apps::{AppKind, Phase, Record, RunAs};
use alloc::{vec, vec::Vec};

fn record(release: &str, front_port: u16) -> Record {
    Record::build()
        .release(release.into())
        .kind(AppKind::Compose)
        .title(None)
        .run_as(RunAs::Notshared)
        .front_port(front_port)
        .app_port(None)
        .phase(Phase::Running)
        .message(None)
        .updated_at(0)
        .done()
}

fn from(ports: (u16, u16)) -> Config {
    Config {
        ports,
        builtin: Vec::new(),
        reserved: Vec::new(),
        taken: Vec::new(),
    }
}

#[test]
fn front_ports_are_kept_on_update_and_allocated_lowest_first() {
    let records = vec![record("a", 30000), record("b", 30002)];
    let three = from((30000, 30002));
    assert_eq!(three.allocate_port(&records, &[], "b"), Some(30002));
    assert_eq!(three.allocate_port(&records, &[], "c"), Some(30001));
    assert_eq!(three.allocate_port(&records, &[30001], "c"), None);
    let full = vec![record("a", 30000), record("b", 30001)];
    assert_eq!(from((30000, 30001)).allocate_port(&full, &[], "c"), None);
    let range = Config::parse_port_range("30000-30099");
    assert_eq!(range, Some((30000, 30099)));
    assert_eq!(Config::parse_port_range("80-90"), None);
}
