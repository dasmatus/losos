use alloc::{format, string::String, vec::Vec};

use super::Written;
use crate::Kind;

fn says(kind: Kind, text: &str) -> Vec<String> {
    let flaws = Written::whole(kind, text).flaws().into_iter();
    flaws
        .map(|(marked, says)| format!("{marked}: {says}"))
        .collect()
}

fn job(text: &str) -> Vec<String> {
    says(
        Kind::Workflow,
        &format!("on: push\njobs:\n  a:\n    {text}\n    steps:\n      - run: x\n"),
    )
}

fn service(text: &str) -> Vec<String> {
    says(
        Kind::Compose,
        &format!("services:\n  web:\n    image: x\n    {text}\n"),
    )
}

#[test]
fn whole_files_have_nothing_wrong() {
    let workflow = "name: ci\non:\n  push:\n    branches: [main]\n  workflow_dispatch:\npermissions:\n  contents: read\nenv:\n  A: 1\njobs:\n  build:\n    runs-on: ubuntu-latest\n    strategy:\n      matrix:\n        os: [a, b]\n    outputs:\n      sha: ${{ steps.it.outputs.sha }}\n    steps:\n      - uses: actions/checkout@v4\n      - id: it\n        name: Say\n        if: ${{ matrix.os == 'a' }}\n        run: |\n          echo \"sha=1\" >> \"$GITHUB_OUTPUT\"\n  after:\n    needs: [build]\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo ${{ needs.build.outputs.sha }}\n";
    let said = says(Kind::Workflow, workflow);
    assert_eq!(said, Vec::<String>::new());
    let compose = "x-losos:\n  port: 8080\nservices:\n  web:\n    image: a\n    volumes:\n      - ./site:/site:ro\n      - data:/b\n    environment:\n      A: \"1\"\n    depends_on:\n      db:\n        condition: service_healthy\n  db:\n    image: c\nvolumes:\n  data: {}\n";
    assert_eq!(says(Kind::Compose, compose), Vec::<String>::new());
    let machine = "#cloud-config\nusers:\n  - default\n  - name: ana\n    sudo: ALL=(ALL) NOPASSWD:ALL\nssh_pwauth: no\nruncmd:\n  - [ls, -l]\n  - echo a\nmounts:\n  - [/dev/vdb, /data]\npackages: [git]\n";
    assert_eq!(says(Kind::CloudInit, machine), Vec::<String>::new());
}

#[test]
fn a_key_nobody_reads_is_marked() {
    assert_eq!(job("run-on: x"), ["run-on: key run-on"]);
    assert_eq!(
        service("privileged: true"),
        ["privileged: refused privileged"]
    );
    assert_eq!(service("x-note: hi"), Vec::<String>::new());
}

#[test]
fn a_value_of_another_kind_is_marked() {
    assert_eq!(job("timeout-minutes: soon"), ["soon: number"]);
    assert_eq!(
        job("timeout-minutes: ${{ matrix.wait }}"),
        Vec::<String>::new()
    );
    assert_eq!(job("continue-on-error: maybe"), ["maybe: boolean"]);
    assert_eq!(
        service("restart: sometimes"),
        ["sometimes: choice unless-stopped, always, on-failure, no"]
    );
    assert_eq!(service("ports: 80"), ["80: list"]);
    assert_eq!(service("healthcheck: yes"), ["yes: mapping"]);
}

#[test]
fn a_name_the_file_does_not_have_is_marked() {
    assert_eq!(job("needs: [b]"), ["b: reference b"]);
    assert_eq!(
        service("volumes: [\"data:/x\", \"/y\", \"./z:/z\"]"),
        ["data:/x: reference data"]
    );
}

#[test]
fn what_is_missing_is_said_on_the_name_above() {
    let text = "services:\n  web:\n    restart: always\n";
    assert_eq!(says(Kind::Compose, text), ["web: missing image"]);
    assert_eq!(says(Kind::Workflow, "on: push\n"), ["on: missing jobs"]);
}

#[test]
fn a_workflow_nothing_starts_is_marked() {
    let text = "on: pull_request\njobs:\n  a:\n    steps:\n      - run: x\n";
    let said = says(Kind::Workflow, text);
    assert_eq!(said[0], "pull_request: choice push, workflow_dispatch");
    assert_eq!(said[1], "on: event");
}

#[test]
fn what_only_mesh_ci_finds_is_said_too() {
    let text =
        "on: push\njobs:\n  a:\n    needs: b\n    steps: []\n  b:\n    needs: a\n    steps: []\n";
    let said = says(Kind::Workflow, text);
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with("jobs: workflow "), "{}", said[0]);
}

#[test]
fn a_mistake_in_the_yaml_comes_first() {
    let said = says(Kind::Compose, "services:\n  web:\n   image: x\n  - y\n");
    assert_eq!(said.len(), 1, "{said:?}");
}
