use super::Refused;
use crate::fake::Fake;
use crate::Life;
use alloc::vec::Vec;
use serde_json::{json, Value};

struct Said;

impl Said {
    fn ready() -> &'static str {
        "[   42.1] losos-t3code[812]: listening on 0.0.0.0:80\n"
    }

    fn machine(docker: Fake) -> Value {
        docker.disk().report(true, None)["machine"].clone()
    }
}

#[test]
fn the_machine_says_where_it_stands() {
    let row = |state: &str, problem: Value| json!({ "state": state, "problem": problem });
    let running = |console: &str| Said::machine(Fake::default().with(Life::Running, console, ""));
    assert_eq!(Said::machine(Fake::default()), row("starting", json!(null)));
    let made = Fake::default().with(Life::Between, "", "");
    assert_eq!(Said::machine(made), row("starting", json!(null)));
    assert_eq!(running("booting\n"), row("starting", json!(null)));
    assert_eq!(running(Said::ready()), row("ready", json!(null)));
    let ended = Fake::default().with(Life::Ended, Said::ready(), "one\nError: no KVM\n\n");
    assert_eq!(Said::machine(ended), row("failed", json!("Error: no KVM")));
    let silent = Fake::default().with(Life::Running, "", "").silent();
    assert_eq!(Said::machine(silent), row("unavailable", json!(null)));
}

#[test]
fn a_word_far_up_the_console_still_counts() {
    let console = [Said::ready(), "1\n2\n3\n4\n"].concat();
    let docker = Fake::default().with(Life::Running, &console, "");
    assert_eq!(Said::machine(docker)["state"], "ready");
}

#[test]
fn off_or_blocked_there_is_no_machine() {
    let off = json!({ "enabled": false, "blocked": null, "machine": null, "kept": true });
    assert_eq!(Fake::default().disk().report(false, None), off);
    for why in ["sharing", "mesh"] {
        let blocked = json!({ "enabled": true, "blocked": why, "machine": null, "kept": false });
        assert_eq!(Fake::default().disk().report(true, Some(why)), blocked);
    }
    assert_eq!(Fake::default().report(false, None)["kept"], false);
    assert_eq!(
        Fake::default().disk().silent().report(false, None)["kept"],
        false
    );
}

#[test]
fn a_kept_disk_goes_after_the_container_that_held_it() {
    let held = Fake::default().disk().with(Life::Ended, "", "");
    assert_eq!(held.remove(false), (Ok(()), ["container", "disk"].to_vec()));
    let free = Fake::default().disk();
    assert_eq!(free.remove(false), (Ok(()), ["disk"].to_vec()));
}

#[test]
fn a_disk_that_is_not_kept_stays() {
    let refused = (Err(Refused::NotKept), Vec::new());
    assert_eq!(Fake::default().disk().remove(true), refused);
    assert_eq!(Fake::default().remove(false), refused);
    assert_eq!(Refused::NotKept.status(), 409);
    let running = Fake::default().disk().with(Life::Running, "", "");
    assert_eq!(running.remove(false), (Err(Refused::Busy), Vec::new()));
    let (answer, done) = Fake::default().disk().silent().remove(false);
    assert_eq!((answer.unwrap_err().status(), done.len()), (503, 0));
}
