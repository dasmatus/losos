//! Tests of the dispatcher against an edge and a forge in memory.

use super::fakes::{archive, FakeForge, FakeMesh};
use super::{Ci, Incoming, Place};
use crate::ci::db::{NewRun, Store};
use crate::ci::net::Report;
use crate::ci::workflow::Event;
use losos_states::State;
use serde_json::{json, Map};
use std::path::PathBuf;
use std::sync::Arc;

/// A build, a matrix that needs it, and a job that stays home.
fn workflow() -> &'static str {
    "
name: CI
on: [push, workflow_dispatch]
jobs:
  build:
    runs-on: ubuntu-latest
    outputs:
      version: ${{ steps.v.outputs.version }}
    steps:
      - id: v
        run: echo version=1.2 >> $GITHUB_OUTPUT
  test:
    needs: build
    runs-on: ubuntu-latest
    strategy:
      matrix:
        part: [1, 2]
    steps:
      - run: echo ${{ needs.build.outputs.version }} ${{ matrix.part }}
  local:
    runs-on: [self-hosted]
    steps:
      - run: echo here
"
}

fn setup(up: bool) -> (Ci, Arc<FakeMesh>, Arc<FakeForge>, PathBuf) {
    setup_with(up, workflow())
}

fn setup_with(up: bool, wf: &str) -> (Ci, Arc<FakeMesh>, Arc<FakeForge>, PathBuf) {
    let dir = tempfile::tempdir().unwrap().keep();
    let mesh = Arc::new(FakeMesh {
        up,
        ..FakeMesh::default()
    });
    let forge = Arc::new(FakeForge {
        archive: archive(&[(".github/workflows/ci.yml", wf), ("README", "hi")]),
    });
    let ci = Ci::new(
        Store::in_memory().unwrap(),
        Box::new(mesh.clone()),
        Box::new(forge.clone()),
        Place {
            dir: dir.clone(),
            box_id: "box-1".into(),
            server_url: "https://box-1.local/git".into(),
            private_on_mesh: false,
            window: Some(("23:00".into(), "07:00".into())),
        },
    );
    (ci, mesh, forge, dir)
}

fn push() -> Incoming {
    Incoming {
        owner: "matus".into(),
        repo: "site".into(),
        private: false,
        event: Event::Push {
            r#ref: "refs/heads/main".into(),
            before: "0".repeat(40),
            after: "a".repeat(40),
            pusher: "matus".into(),
        },
    }
}

/// Jobs for joined computers, one of them with a step it may not have.
fn fleet() -> &'static str {
    "
name: Fleet
on: [push]
jobs:
  update:
    runs-on: [losos-desktop, '${{ matrix.computer }}']
    strategy:
      matrix:
        computer: [reception, Laptop-7]
    steps:
      - uses: losos/desktop-update
      - uses: losos/desktop-lock
        with:
          user: bob
  shell:
    runs-on: [losos-desktop, reception]
    steps:
      - run: rm -rf /
"
}

#[test]
fn desktop_jobs_wait_for_their_computer_and_take_only_fixed_steps() {
    let (ci, mesh, _forge, dir) = setup_with(true, fleet());
    let run = ci.on_event(&push()).unwrap()[0];
    assert!(mesh.names().is_empty(), "no desktop job goes to the edge");
    let jobs = ci.store.jobs(run).unwrap();
    let placed: Vec<&str> = jobs.iter().map(|j| j.placement.as_str()).collect();
    assert!(placed.contains(&"desktop:reception"));
    assert!(placed.contains(&"desktop:laptop-7"));
    let shell = jobs.iter().find(|j| j.job_key == "shell").unwrap();
    assert_eq!(shell.state, State::Error);
    assert!(ci.read_log(shell.id, 0).contains("not run"));

    // This box's own runner never takes them, nor another computer.
    assert!(ci.store.take_box_job("box-1").unwrap().is_none());
    assert!(ci.claim_desktop("front-desk", 0).unwrap().is_none());

    let work = ci.claim_desktop("Reception", 0).unwrap().unwrap();
    assert_eq!(work.kind, "desktop");
    assert_eq!(work.payload["desktop"], "reception");
    assert_eq!(
        work.payload["steps"],
        json!([
            { "uses": "losos/desktop-update", "with": {}, "name": "losos/desktop-update" },
            { "uses": "losos/desktop-lock", "with": { "user": "bob" }, "name": "losos/desktop-lock" },
        ])
    );
    assert!(work.payload.get("env").is_none() && work.payload.get("contexts").is_none());
    let id: i64 = work.id.parse().unwrap();

    // Only its own computer reports on it.
    let log = Report {
        log: "updating\n".into(),
        ..Report::default()
    };
    assert!(ci.report_desktop("laptop-7", id, &log).is_err());
    assert!(!ci.report_desktop("reception", id, &log).unwrap());

    ci.cancel_run(run, "matus").unwrap();
    assert!(
        ci.report_desktop("reception", id, &log).unwrap(),
        "told to stop"
    );
    let done = Report {
        state: Some(State::Cancelled),
        ..Report::default()
    };
    assert!(!ci.report_desktop("reception", id, &done).unwrap());
    assert_eq!(ci.store.job(id).unwrap().unwrap().state, State::Cancelled);
    // Over is over: a late report changes nothing.
    assert!(ci.report_desktop("reception", id, &log).unwrap());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn planners_at_the_same_time_add_each_job_once() {
    let (ci, _mesh, _forge, dir) = setup(true);
    let run = ci.on_event(&push()).unwrap()[0];
    let build = ci
        .store
        .jobs(run)
        .unwrap()
        .into_iter()
        .find(|j| j.job_key == "build")
        .unwrap();
    let mut outs = Map::new();
    outs.insert("version".into(), json!("1.2"));
    ci.store
        .set_job_state(build.id, State::Success, None, Some(0), Some(&outs))
        .unwrap();
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| ci.advance(run).unwrap());
        }
    });
    let tests = ci
        .store
        .jobs(run)
        .unwrap()
        .into_iter()
        .filter(|j| j.job_key == "test")
        .count();
    assert_eq!(tests, 2);
    let _ = std::fs::remove_dir_all(dir);
}

mod graph;
mod log;
mod runs;
