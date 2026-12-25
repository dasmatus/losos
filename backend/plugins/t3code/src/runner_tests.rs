use super::Refused;
use crate::fake::Fake;
use crate::Life;
use alloc::string::ToString;
use alloc::vec::Vec;
use serde_json::json;

#[test]
fn each_copy_says_where_it_stands() {
    let report = Fake::default()
        .with(2, Life::Running, "booting\n", "")
        .with(3, Life::Running, "Code: BGBW-THGW\n", "")
        .with(
            4,
            Life::Running,
            "Code: BGBW-THGW\nlosos-t3code: connected\n",
            "",
        )
        .with(
            5,
            Life::Ended,
            "Code: BGBW-THGW\n",
            "one\nError: no KVM\n\n",
        )
        .disks(&[1, 2, 3, 4, 5])
        .report(Some("5"), None);
    let row = |number: u64, state: &str| json!({ "number": number, "state": state, "code": null, "url": null, "problem": null });
    let mut waiting = row(3, "waiting");
    waiting["code"] = json!("BGBW-THGW");
    waiting["url"] = json!("https://accounts.t3.codes/device?user_code=BGBW-THGW");
    let mut failed = row(5, "failed");
    failed["problem"] = json!("Error: no KVM");
    let machines = [
        row(1, "starting"),
        row(2, "starting"),
        waiting,
        row(4, "ready"),
        failed,
    ];
    assert_eq!(
        report,
        json!({ "enabled": true, "blocked": null, "machines": machines, "kept": [] })
    );
}

#[test]
fn a_marker_far_up_the_console_still_counts() {
    let console = "losos-t3code: connected\n1\n2\n3\n4\n";
    let report = Fake::default()
        .with(1, Life::Running, console, "")
        .report(Some("1"), None);
    assert_eq!(report["machines"][0]["state"], "ready");
}

#[test]
fn a_silent_docker_makes_every_copy_unavailable() {
    let docker = Fake::default().disks(&[3]).silent();
    let report = docker.report(Some("2"), None);
    assert_eq!(report["machines"][0]["state"], "unavailable");
    assert_eq!(report["machines"][1]["state"], "unavailable");
    assert_eq!(report["kept"], json!([]));
}

#[test]
fn a_runner_that_is_off_or_blocked_has_no_copies() {
    let off = Fake::default().disks(&[1]).report(None, None);
    assert_eq!(
        off,
        json!({ "enabled": false, "blocked": null, "machines": [], "kept": [1] })
    );
    let blocked = |why| Fake::default().disks(&[1, 2]).report(Some("1"), Some(why));
    for why in ["sharing", "mesh"] {
        assert_eq!(
            blocked(why),
            json!({ "enabled": true, "blocked": why, "machines": [], "kept": [2] })
        );
    }
}

#[test]
fn disks_past_the_last_copy_are_kept() {
    let docker = Fake::default().disks(&[16, 1, 3, 2]);
    assert_eq!(docker.report(Some("2"), None)["kept"], json!([3, 16]));
}

#[test]
fn a_kept_disk_goes_after_the_container_that_held_it() {
    let held = Fake::default().with(3, Life::Ended, "", "").disks(&[3]);
    let done = ["container".to_string(), "t3code-3".to_string()];
    assert_eq!(held.remove(3), (Ok(()), done.to_vec()));
    let free = Fake::default().disks(&[3]);
    assert_eq!(free.remove(3), (Ok(()), done[1..].to_vec()));
}

#[test]
fn a_disk_that_is_not_kept_stays() {
    let disks = || Fake::default().disks(&[1, 2, 3]);
    for number in [1, 2, 4] {
        let refused = (Err(Refused::NotKept), Vec::new());
        assert_eq!(disks().remove(number), refused, "{number}");
    }
    assert_eq!(Refused::NotKept.status(), 409);
    let running = disks().with(3, Life::Running, "", "");
    assert_eq!(running.remove(3), (Err(Refused::Busy), Vec::new()));
    let (answer, done) = disks().silent().remove(3);
    assert_eq!((answer.unwrap_err().status(), done.len()), (503, 0));
}
