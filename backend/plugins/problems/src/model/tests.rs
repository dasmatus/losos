use super::*;
use alloc::format;

fn entry(fields: &[(&str, &str)]) -> Value {
    let mut v = json!({});
    for (k, val) in fields {
        v[*k] = json!(val);
    }
    v
}

#[test]
fn systemd_says_a_crash_and_a_failure() {
    let crash = event_of(&entry(&[
        ("MESSAGE_ID", PROCESS_EXIT),
        ("UNIT", "losos-cloud.service"),
        ("EXIT_CODE", "dumped"),
        ("EXIT_STATUS", "11"),
        ("__REALTIME_TIMESTAMP", "1793246400000000"),
    ]))
    .unwrap();
    assert_eq!(crash.problem.kind(), Kind::Crashed);
    assert_eq!(crash.problem.signal().as_deref(), Some("SEGV"));
    assert_eq!(crash.at, 1_793_246_400);

    // A stop is not a crash, and an exit code is the failure's to say.
    for (code, status) in [("killed", "15"), ("killed", "9"), ("exited", "1")] {
        assert_eq!(
            event_of(&entry(&[
                ("MESSAGE_ID", PROCESS_EXIT),
                ("UNIT", "x.service"),
                ("EXIT_CODE", code),
                ("EXIT_STATUS", status),
            ])),
            None
        );
    }

    let failed = event_of(&entry(&[
        ("MESSAGE_ID", FAILURE_RESULT),
        ("USER_UNIT", "app.service"),
        ("MESSAGE", "app.service: Failed with result 'timeout'."),
    ]))
    .unwrap();
    assert_eq!(failed.problem.result().as_deref(), Some("timeout"));
    assert_eq!(failed.problem.unit().as_deref(), Some("app.service"));
}

#[test]
fn the_kernel_says_out_of_memory_and_segfault() {
    let oom = event_of(&entry(&[
        ("_TRANSPORT", "kernel"),
        (
            "MESSAGE",
            "Out of memory: Killed process 4242 (dockerd) total-vm:1234kB, anon-rss:99kB",
        ),
    ]))
    .unwrap();
    assert_eq!(oom.problem.kind(), Kind::OutOfMemory);
    assert_eq!(oom.problem.process().as_deref(), Some("dockerd"));
    let segv = event_of(&entry(&[
        ("_TRANSPORT", "kernel"),
        (
            "MESSAGE",
            "ollama[812]: segfault at 0 ip 00007f sp 00007f error 4 in x",
        ),
    ]))
    .unwrap();
    assert_eq!(segv.problem.process().as_deref(), Some("ollama"));
    let gp = event_of(&entry(&[
        ("_TRANSPORT", "kernel"),
        (
            "MESSAGE",
            "traps: dendrite[77] general protection fault ip:1 sp:2 error:0",
        ),
    ]))
    .unwrap();
    assert_eq!(gp.problem.process().as_deref(), Some("dendrite"));
    assert_eq!(
        event_of(&entry(&[
            ("_TRANSPORT", "kernel"),
            ("MESSAGE", "usb 1-1: new device")
        ])),
        None
    );
    // Binary fields come as bytes.
    let bytes = json!({"_TRANSPORT": "kernel", "MESSAGE": "a[1]: segfault at 0".bytes().collect::<Vec<u8>>()});
    assert!(event_of(&bytes).is_some());
}

#[test]
fn a_problem_seen_again_counts_and_a_dismissed_one_comes_back() {
    let e = |at| Event {
        problem: Problem::build()
            .kind(Kind::Failed)
            .unit(Some(format!("losos-rebuild-{at}.service")))
            .process(None)
            .signal(None)
            .result(Some("exit-code".into()))
            .done(),
        at,
        invocation: None,
    };
    let mut state = State::default();
    let new = state.record(&[e(10), e(20)]);
    assert_eq!(new.len(), 1);
    let id = new[0].clone();
    let kept = state.get(&id).unwrap();
    assert_eq!((kept.count, kept.first, kept.last), (2, 10, 20));
    assert_eq!(kept.unit.as_deref(), Some("losos-rebuild-20.service"));
    state.get_mut(&id).unwrap().dismissed_at_count = Some(2);
    assert!(state.get(&id).unwrap().dismissed());
    assert_eq!(state.record(&[e(30)]), [] as [alloc::string::String; 0]);
    assert!(!state.get(&id).unwrap().dismissed());

    let back = State::parse(Some(serde_json::to_vec(&state).unwrap().as_slice()));
    assert_eq!(back, state);
    let listed = list(&state, Some("dasmatus/losos"));
    assert_eq!(listed["reporting"]["repository"], "dasmatus/losos");
    assert_eq!(listed["problems"][0]["count"], 3);
    assert!(listed["problems"][0]["title"]
        .as_str()
        .unwrap()
        .contains("failed (exit-code)"));
}

#[test]
fn a_documented_problem_names_its_page() {
    let kept = Kept {
        id: "x".into(),
        kind: "failed".into(),
        unit: None,
        process: None,
        signal: None,
        result: None,
        first: 0,
        last: 0,
        count: 1,
        dismissed_at_count: None,
        documented: Some("out-of-room".into()),
        sent: None,
        stopped: None,
    };
    assert_eq!(
        view(&kept)["documented"]["page"],
        "troubleshooting/out-of-room"
    );
    assert_eq!(
        view(&kept)["documented"]["title"]["sk"],
        "Nedostatok miesta"
    );
}

#[test]
fn people_are_names_to_take_out() {
    let names = people_names(&json!({"people": [
        {"name": "eva", "displayName": "Eva Nová", "email": "eva@example.org"}
    ]}));
    assert!(names.contains(&"eva".to_owned()));
    assert!(names.contains(&"Nová".to_owned()));
    assert!(names.contains(&"eva@example.org".to_owned()));
}
