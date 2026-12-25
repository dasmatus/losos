//! The builds in memory, from start to end.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde_json::json;

use super::Given;
use crate::builder::{
    Attempt, Builds, Compiled, Ending, Fault, Kept, Kind, Limit, Request, Status, StepKind, Trial,
    TryReport,
};

/// Builds that were asked for.
struct Asked;

impl Asked {
    fn request() -> Request {
        Request::parse(&Given::prompt("a clock")).unwrap()
    }

    /// One build under way, and its id.
    fn one() -> (Builds, String) {
        let mut builds = Builds::default();
        let id = builds.start(&Self::request(), 100).unwrap().id().clone();
        (builds, id)
    }

    fn kept(text: &str) -> Kept {
        Kept::new(
            Attempt::judge(
                Kind::Widget,
                Given::streamed(text),
                Given::name_chars(),
                |_| Compiled::default(),
            ),
            vec!["still wrong".into()],
        )
    }
}

#[test]
fn one_build_runs_at_a_time_and_the_last_ten_are_kept() {
    let (mut builds, id) = Asked::one();
    assert_eq!(id, "b100-1");
    assert!(builds.runs(&id));
    let refused = builds.start(&Asked::request(), 101).unwrap_err();
    assert_eq!(refused.status(), 409);
    for now in 0..12 {
        builds.abandon();
        builds.start(&Asked::request(), now).unwrap();
    }
    let list = builds.list();
    assert_eq!(list.len(), Limit::KeptBuilds.value());
    assert_eq!(list[0]["id"], "b11-13");
    assert_eq!(builds.get(&id), None);
}

#[test]
fn a_build_in_the_list_has_no_files_in_it() {
    let (builds, id) = Asked::one();
    assert_eq!(
        serde_json::to_string(&builds.list()[0]).unwrap(),
        json!({
            "id": id, "kind": "widget", "status": "running", "prompt": "a clock",
            "revision": false, "created_at": 100, "finished_at": null, "lines": 0,
            "fixing": false, "steps": 0, "fault": null, "has_source": false
        })
        .to_string()
    );
}

#[test]
fn a_stopped_build_stays_stopped() {
    let (mut builds, id) = Asked::one();
    let stopped = builds.stop(&id, 105).unwrap();
    assert_eq!(stopped.status(), Status::Stopped);
    assert_eq!(stopped.finished_at(), Some(105));
    assert!(builds.stopped(&id));
    assert_eq!(builds.stop(&id, 200).unwrap().finished_at(), Some(105));
    assert_eq!(builds.stop("b0-0", 200).unwrap_err().status(), 404);

    let kept = Asked::kept("```html\n<p></p>\n```");
    assert_eq!(builds.finish(&id, 300, Some(kept), None), Ending::Gone);
    assert_eq!(*builds.get(&id).unwrap().files(), None);
    assert!(!builds.runs(&id));
}

#[test]
fn a_try_takes_one_report_and_only_the_one_asked_for() {
    let (mut builds, id) = Asked::one();
    let report = TryReport::default;
    assert_eq!(
        builds.tried("b0-0", "t0", report()).unwrap_err().status(),
        404
    );
    assert_eq!(builds.tried(&id, "t0", report()).unwrap_err().status(), 409);
    builds
        .get_mut(&id)
        .unwrap()
        .ask(Trial::new("t0".into(), "run()".into()));
    assert_eq!(builds.get(&id).unwrap().code().as_deref(), Some("run()"));
    assert_eq!(builds.tried(&id, "t1", report()).unwrap_err().status(), 409);
    assert_eq!(
        builds.tried(&id, "t0", report()).unwrap(),
        json!({ "taken": true })
    );
    assert_eq!(builds.tried(&id, "t0", report()).unwrap_err().status(), 409);
    assert_eq!(builds.take_report(&id, "t1"), None);
    assert_eq!(builds.take_report(&id, "t0"), Some(report()));
    assert_eq!(builds.take_report(&id, "t0"), None);
}

#[test]
fn a_step_runs_until_it_ends_with_what_it_found() {
    let (mut builds, id) = Asked::one();
    let build = builds.get_mut(&id).unwrap();
    build.set_lines(9);
    build.begin(StepKind::Fix, 101);
    assert!(build.fixing() && build.steps()[0].running());
    assert_eq!(build.lines(), 0);
    build.end(&["wrong".into()], vec!["h1: Hi".into()], true);
    let step = &build.steps()[0];
    assert!(!step.running() && step.skipped());
    assert_eq!((step.kind(), step.started_at()), (StepKind::Fix, 101));
    assert_eq!(*step.problems(), ["wrong"]);
    assert_eq!(*step.shown(), ["h1: Hi"]);
}

#[test]
fn a_build_ends_with_its_best_answer_or_the_reason_it_has_none() {
    let ended = |kept: Option<Kept>, failure: Option<&str>| {
        let (mut builds, id) = Asked::one();
        let ending = builds.finish(&id, 300, kept, failure);
        (ending, builds.get(&id).unwrap().clone())
    };
    let answer = "```html\n<p></p>\n```\nSummary: A clock.";
    let (ending, done) = ended(Some(Asked::kept(answer)), Some("a later fix failed"));
    assert_eq!(ending, Ending::Done(vec!["still wrong".into()]));
    assert_eq!(done.status(), Status::Done);
    assert_eq!(done.finished_at(), Some(300));
    assert_eq!(done.notes().as_deref(), Some("A clock."));
    assert_eq!(*done.problems(), ["still wrong"]);
    assert_eq!(done.files().as_ref().unwrap().len(), 1);

    let (ending, empty) = ended(Some(Asked::kept("Sorry.")), None);
    assert_eq!(ending, Ending::Nothing(Fault::NoWidget));
    assert_eq!(empty.fault(), Some(Fault::NoWidget));
    assert_eq!(*empty.problems(), Vec::<String>::new());

    for (failure, fault) in [
        (
            Some("ollama: model requires more system memory"),
            Fault::Memory,
        ),
        (Some("curl: exit status: 7"), Fault::Upstream),
        (None, Fault::Upstream),
    ] {
        let (ending, failed) = ended(None, failure);
        assert_eq!(ending, Ending::Failed);
        assert_eq!(failed.status(), Status::Failed);
        assert_eq!(failed.fault(), Some(fault));
    }
}
