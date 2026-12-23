//! What a job may ask for, and the service it becomes.

use losos_jobs::{Ask, Place, Refusal, Rules};

struct Case;

impl Case {
    fn ask() -> Ask {
        serde_json::from_value(serde_json::json!({
            "image": "busybox@sha256:aa", "vcpu": 2, "memoryMib": 1024,
            "maxSeconds": 5400, "command": ["sh", "-c", "echo hi"]
        }))
        .expect("an ask")
    }

    fn rules() -> Rules {
        Rules {
            images: vec!["busybox@sha256:aa".into()],
            memory_mib_per_vcpu: Some(2048),
        }
    }

    fn refused(change: impl FnOnce(&mut Ask)) -> Option<Refusal> {
        let mut ask = Self::ask();
        change(&mut ask);
        ask.check(&Self::rules()).err()
    }
}

#[test]
fn a_job_within_the_rules_is_taken() {
    assert_eq!(Case::refused(|_| ()), None);
}

#[test]
fn a_job_outside_the_rules_is_refused_with_the_reason() {
    let other = Case::refused(|ask| ask.image = "busybox".into());
    assert_eq!(other, Some(Refusal::Image));
    assert_eq!(Case::refused(|ask| ask.vcpu = 0), Some(Refusal::Vcpu));
    assert_eq!(Case::refused(|ask| ask.vcpu = 65), Some(Refusal::Vcpu));
    let wide = Case::refused(|ask| ask.memory_mib = 4097);
    assert_eq!(wide, Some(Refusal::MemoryPerVcpu));
    let long = Case::refused(|ask| ask.max_seconds = 86_401);
    assert_eq!(long, Some(Refusal::Seconds));
    let words = Case::refused(|ask| ask.command = vec!["x".into(); 65]);
    assert_eq!(words, Some(Refusal::Command));
    let zero = Case::refused(|ask| ask.command = vec!["a\0b".into()]);
    assert_eq!(zero, Some(Refusal::Command));
}

#[test]
fn no_allowed_image_means_no_jobs() {
    let none = Rules {
        images: vec![],
        memory_mib_per_vcpu: Some(2048),
    };
    assert_eq!(Case::ask().check(&none), Err(Refusal::NoImages));
}

#[test]
fn hours_are_whole_and_rounded_up() {
    assert_eq!(Case::ask().worst_vcpu_hours(), 3);
    assert_eq!(Case::ask().vcpu_hours(1), 1);
    assert_eq!(Case::ask().vcpu_hours(3600), 2);
}

#[test]
fn the_service_runs_once_fenced_on_one_box() {
    let place = Place {
        name: "job-1",
        node: "box-7",
        windowed: true,
        labels: &[("losos.owner", "ada")],
    };
    let spec = place.spec(&Case::ask());
    assert_eq!(spec["Mode"]["ReplicatedJob"]["TotalCompletions"], 1);
    assert_eq!(spec["Labels"]["losos.owner"], "ada");
    assert_eq!(spec["Labels"][Place::marker()], "job-1");
    let task = &spec["TaskTemplate"];
    assert_eq!(task["RestartPolicy"]["Condition"], "none");
    let rules = serde_json::json!([
        "engine.labels.losos.node==box-7",
        "node.labels.losos.window==open"
    ]);
    assert_eq!(task["Placement"]["Constraints"], rules);
    assert_eq!(task["Resources"]["Limits"]["NanoCPUs"], 2_000_000_000_u64);
    assert_eq!(task["Resources"]["Limits"]["MemoryBytes"], 1_u64 << 30);
    assert_eq!(
        task["Resources"]["Reservations"]["MemoryBytes"],
        1_u64 << 30
    );
    assert!(task["Resources"]["Reservations"].get("Pids").is_none());
    let container = &task["ContainerSpec"];
    assert_eq!(container["User"], "65534:65534");
    assert_eq!(container["ReadOnly"], true);
    assert_eq!(container["CapabilityDrop"][0], "ALL");
    assert_eq!(container["Privileges"]["NoNewPrivileges"], true);
    assert!(task.get("Networks").is_none());
}

#[test]
fn a_box_without_a_window_and_an_image_with_its_own_command() {
    let place = Place {
        name: "job-1",
        node: "box-7",
        windowed: false,
        labels: &[],
    };
    let mut ask = Case::ask();
    ask.command.clear();
    let task = place.spec(&ask)["TaskTemplate"].clone();
    let rules = task["Placement"]["Constraints"].as_array().map(Vec::len);
    assert_eq!(rules, Some(1));
    assert!(task["ContainerSpec"].get("Command").is_none());
}
