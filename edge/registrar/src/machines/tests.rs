use serde_json::{json, Value};

use super::{Machine, Place, Places, Seen};
use crate::engine::Task;
use crate::vms::{Shape, Source, VmProvision};
use losos_states::State;

fn order() -> VmProvision {
    VmProvision::build()
        .order_id("ord_0123456789abcdef01234567".to_string())
        .host("seller-box".to_string())
        .replicas(2)
        .source(Source::Http("https://example.org/disk.qcow2".to_string()))
        .disk_gib(20)
        .memory_mib(4096)
        .efi(true)
        .user_data(None)
        .done()
}

fn spec(secret: Option<(&str, &str)>, emulate: bool) -> Value {
    Machine::build()
        .order(&order())
        .shape(Shape::default())
        .name("vm-0123456789ab-1")
        .place(Place::new(3, 24007))
        .secret(secret)
        .emulate(emulate)
        .done()
        .spec("vm-0123456789ab")
}

#[test]
fn a_replica_is_pinned_to_its_host_and_keeps_its_disk_there() {
    let spec = spec(None, false);
    let task = &spec["TaskTemplate"];
    assert_eq!(
        task["Placement"]["Constraints"],
        json!(["node.labels.losos.appliance==seller-box"])
    );
    let mounts = &task["ContainerSpec"]["Mounts"];
    assert_eq!(mounts[0]["Source"], "vm-0123456789ab-1");
    assert_eq!(mounts[0]["Target"], "/disk");
    assert_eq!(mounts[2]["Source"], "/dev/kvm");
    assert_eq!(spec["Labels"]["losos.market/order"], "vm-0123456789ab");
}

#[test]
fn the_runner_is_told_the_machine_and_its_port() {
    let spec = spec(None, false);
    let env = spec["TaskTemplate"]["ContainerSpec"]["Env"][0].as_str();
    let told = env.and_then(|line| line.strip_prefix("LOSOS_MACHINE="));
    let told: Value = serde_json::from_str(told.expect("the variable")).expect("JSON");
    assert_eq!(told["port"], 22203);
    assert_eq!(told["memory_mib"], 4096);
    assert_eq!(told["source"]["http"], "https://example.org/disk.qcow2");
    assert_eq!(told["efi"], true);
}

#[test]
fn cloud_init_is_a_secret_and_never_in_the_environment() {
    let with = spec(Some(("vm-0123456789ab", "s1")), false);
    let secrets = &with["TaskTemplate"]["ContainerSpec"]["Secrets"];
    assert_eq!(secrets[0]["SecretID"], "s1");
    assert_eq!(secrets[0]["File"]["Name"], "user-data");
    let without = spec(None, false);
    let container = &without["TaskTemplate"]["ContainerSpec"];
    assert!(container.get("Secrets").is_none());
}

#[test]
fn an_emulated_machine_asks_for_no_device() {
    let spec = spec(None, true);
    assert!(!spec.to_string().contains("/dev/kvm"));
}

#[test]
fn places_are_free_on_both_ends_and_a_full_box_has_none() {
    let mut places = Places::default();
    let first = places.free("a", 2, (24000, 24999)).expect("room");
    assert_eq!((first[1].slot(), first[1].edge_port()), (1, 24001));
    places
        .taken_mut()
        .extend(first.iter().map(|p| ("a".to_string(), *p)));
    // Another box starts at its own slot 0, on a port nobody has.
    let other = places.free("b", 1, (24000, 24999)).expect("room");
    assert_eq!((other[0].slot(), other[0].edge_port()), (0, 24002));
    assert!(places.free("a", 15, (24000, 24999)).is_none());
    assert!(places.free("b", 1, (24000, 24001)).is_none());
}

#[test]
fn a_machine_reads_running_failed_or_stopped_from_its_tasks() {
    let service = |name: &str, replicas: u64| {
        json!({
            "ID": format!("id-{name}"),
            "Spec": { "Name": name, "Mode": { "Replicated": { "Replicas": replicas } } },
        })
    };
    let task = |service: &str, state: &str| {
        Task::build()
            .id("t".into())
            .service(format!("id-{service}"))
            .node(None)
            .state(State::read(state))
            .desired(State::Running)
            .error(String::new())
            .exit_code(None)
            .created(String::new())
            .done()
    };
    let seen = Seen::new(
        ["up", "new", "bad"]
            .map(|name| service(name, 1))
            .into_iter()
            .chain([service("off", 0)])
            .collect(),
        vec![
            task("up", "failed"),
            task("up", "running"),
            task("new", "starting"),
            task("bad", "rejected"),
            task("bad", "failed"),
            task("bad", "failed"),
        ],
    );
    let names = ["up", "new", "bad", "off", "gone"].map(str::to_string);
    let words = seen.statuses(names.to_vec());
    let words = serde_json::to_value(words).expect("JSON");
    let words: Vec<_> = (0..5).map(|at| &words[at]["status"]).collect();
    assert_eq!(
        words,
        ["Running", "Preparing", "Failed", "Stopped", "Preparing"]
    );
}

/// `nix/tests/swarm-machines` starts a real guest from this very file, so
/// what the edge asks for and what was tried cannot drift apart. After a
/// wanted change, copy what this test prints.
#[test]
fn the_service_is_the_one_the_vm_test_runs() {
    let made = spec(Some(("vm-0123456789ab", "SECRET")), false);
    let tried = include_str!("service.json");
    let tried: Value = serde_json::from_str(tried).expect("JSON");
    assert_eq!(made, tried, "{made:#}");
}
