//! Tests of `db`.

use super::{NewJob, NewRun, Store};
use losos_states::State;
use serde_json::Map;

mod older;

impl Store {
    pub(crate) fn in_memory() -> anyhow::Result<Store> {
        Self::migrate(losos_db::Connection::open_in_memory()?)
    }
}

fn new_run<'a>() -> NewRun<'a> {
    NewRun {
        owner: "matus",
        repo: "site",
        private: false,
        workflow_file: ".github/workflows/ci.yml",
        workflow_name: "CI",
        workflow_text: "",
        event: "push",
        event_json: "{}",
        sha: "a",
        git_ref: "refs/heads/main",
        title: "main",
        actor: "matus",
    }
}

#[test]
fn runs_are_numbered_per_workflow() {
    let s = Store::in_memory().unwrap();
    let a = s.create_run(&new_run(), State::Queued, "").unwrap();
    let b = s.create_run(&new_run(), State::Queued, "").unwrap();
    assert_eq!(s.run(a).unwrap().unwrap().number, 1);
    assert_eq!(s.run(b).unwrap().unwrap().number, 2);
    assert_eq!(s.active_runs().unwrap().len(), 2);
    s.set_run_state(a, State::Success, "").unwrap();
    let a = s.run(a).unwrap().unwrap();
    assert!(a.finished.is_some());
    assert_eq!(s.active_runs().unwrap().len(), 1);
    let page = s.runs(Some(("matus", "site")), None, 1).unwrap();
    assert_eq!(page[0].id, b);
    assert_eq!(s.runs(None, Some(b), 10).unwrap()[0].id, a.id);
}

#[test]
fn a_box_job_is_taken_once() {
    let s = Store::in_memory().unwrap();
    let run = s.create_run(&new_run(), State::Running, "").unwrap();
    let m = Map::new();
    let queued = |key, placement| NewJob {
        placement,
        state: State::Queued,
        ..NewJob::bare(key, State::Queued, &m)
    };
    s.add_job(run, &queued("a", "mesh")).unwrap();
    let j = s.add_job(run, &queued("b", "box")).unwrap();
    let taken = s.take_box_job("box-1").unwrap().unwrap();
    assert_eq!(taken.id, j);
    assert_eq!(taken.state, State::Running);
    assert!(s.take_box_job("box-1").unwrap().is_none());
    let mut outs = Map::new();
    outs.insert("v".into(), "1".into());
    s.set_job_state(j, State::Success, None, Some(0), Some(&outs))
        .unwrap();
    let done = s.job(j).unwrap().unwrap();
    assert_eq!(done.outputs["v"], "1");
    assert_eq!(done.runner, "box-1");
    assert!(done.finished.is_some());
    s.set_run_state(run, State::Success, "").unwrap();
    let gone = s.forget_before(Store::now() + 1).unwrap();
    assert_eq!(gone.len(), 2);
    assert!(s.run(run).unwrap().is_none());
}

#[test]
fn a_run_with_a_word_from_a_newer_losos_still_reads() {
    let s = Store::in_memory().unwrap();
    let run = s.create_run(&new_run(), State::Running, "").unwrap();
    s.conn()
        .execute("UPDATE runs SET state = 'hibernating'", [])
        .unwrap();
    let read = s.run(run).unwrap().unwrap();
    assert_eq!((read.state, read.number), (State::Unknown, 1));
    assert_eq!(serde_json::to_value(&read).unwrap()["state"], "unknown");
}
