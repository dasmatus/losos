//! The steps of a job run on the host sandbox.

use super::super::sandbox::Host;
use super::*;
use crate::ci::workflow::yaml_to_json;

fn temp() -> PathBuf {
    use std::sync::atomic::Ordering;
    let d = std::env::temp_dir().join(format!(
        "losos-ci-job-{}-{}",
        std::process::id(),
        TEST_DIRS.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn payload(steps: &str, outputs: &Value) -> Value {
    let steps: serde_yaml::Value = serde_yaml::from_str(steps).unwrap();
    json!({
        "name": "t",
        "env": { "GREETING": "hi ${{ matrix.n }}" },
        "defaults": { "run": {} },
        "steps": yaml_to_json(&steps),
        "outputs": outputs,
        "contexts": {
            "github": { "sha": "a", "event": {}, "repository": "matus/site" },
            "matrix": { "n": 2 },
            "needs": {},
            "secrets": {},
            "vars": {},
            "inputs": {},
        },
    })
}

fn go(p: &Value, setup: impl FnOnce(&Dirs)) -> (Outcome, String) {
    let root = temp();
    let dirs = Dirs::new(&root).unwrap();
    setup(&dirs);
    let mut host = Host::new(&dirs);
    let mut lines = Vec::new();
    let mut log = |l: &str| lines.push(l.to_string());
    let fetch = |_: &str, _: &str| -> anyhow::Result<Vec<u8>> { anyhow::bail!("offline") };
    let mut job = Job {
        payload: p,
        dirs: &dirs,
        runner_name: "box-1",
        sandbox: &mut host,
        fetch: &fetch,
        pm: None,
        keep: &|_, _| Ok(()),
        stop: &|| false,
        log: &mut log,
    };
    let out = run(&mut job);
    let _ = std::fs::remove_dir_all(root);
    (out, lines.join("\n"))
}

#[test]
fn steps_env_outputs_and_masks() {
    let p = payload(
        r#"
- id: one
  run: |
    echo "$GREETING"
    echo "word=hello" >> "$GITHUB_OUTPUT"
    echo "LATER=from-env" >> "$GITHUB_ENV"
    echo "::add-mask::s3cret"
    echo "the s3cret is safe"
- id: two
  if: steps.one.outputs.word == 'hello'
  run: echo "$LATER ${{ steps.one.outputs.word }}"
- run: exit 3
  continue-on-error: true
- name: never
  if: failure()
  run: echo should not run
- run: echo "after"
"#,
        &json!({ "word": "${{ steps.one.outputs.word }}" }),
    );
    let (out, log) = go(&p, |_| {});
    assert_eq!(out.state, "success", "{log}");
    assert_eq!(out.outputs["word"], "hello");
    assert!(log.contains("hi 2"), "{log}");
    assert!(log.contains("from-env hello"), "{log}");
    assert!(log.contains("the *** is safe"), "{log}");
    assert!(!log.contains("should not run"));
    assert!(log.contains("##[group]never\n##[skipped]"), "{log}");
}

#[test]
fn a_failure_skips_the_rest_but_always_runs() {
    let p = payload(
        r#"
- run: "false"
- run: echo skipped
- if: always()
  run: echo cleanup
- if: failure()
  run: echo "status ${{ job.status }}"
"#,
        &json!({}),
    );
    let (out, log) = go(&p, |_| {});
    assert_eq!(out.state, "failure");
    assert!(log.contains("cleanup"));
    assert!(log.contains("status failure"), "{log}");
    assert!(!log.contains("\nskipped"));
}

#[test]
fn composite_and_local_actions() {
    let p = payload(
        r#"
- uses: actions/checkout@v4
- id: greet
  uses: ./.github/actions/greet
  with:
    who: mesh
- run: echo "said ${{ steps.greet.outputs.said }}"
- uses: actions/cache@v4
  id: cache
- run: echo "hit ${{ steps.cache.outputs.cache-hit }}"
"#,
        &json!({}),
    );
    let (out, log) = go(&p, |d| {
        let a = d.workspace.join(".github/actions/greet");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::write(
            a.join("action.yml"),
            r#"
name: greet
inputs:
  who: { required: true }
  how: { default: hello }
outputs:
  said: { value: "${{ steps.s.outputs.text }}" }
runs:
  using: composite
  steps:
    - id: s
      shell: bash
      run: |
        echo "${{ inputs.how }} $INPUT_WHO"
        echo "text=${{ inputs.how }} ${{ inputs.who }}" >> "$GITHUB_OUTPUT"
"#,
        )
        .unwrap();
    });
    assert_eq!(out.state, "success", "{log}");
    assert!(log.contains("hello mesh"), "{log}");
    assert!(log.contains("said hello mesh"), "{log}");
    assert!(log.contains("hit false"), "{log}");
    assert!(log.contains("already in the workspace"));
}

#[test]
fn path_and_timeouts() {
    let p = payload(
        r#"
- run: |
    mkdir -p "$HOME/bin"
    printf '#!/bin/sh\necho tool ran\n' > "$HOME/bin/mytool"
    chmod +x "$HOME/bin/mytool"
    echo "$HOME/bin" >> "$GITHUB_PATH"
- run: mytool
- run: sleep 5
  timeout-minutes: 0.01
"#,
        &json!({}),
    );
    let (out, log) = go(&p, |_| {});
    assert!(log.contains("tool ran"), "{log}");
    assert!(log.contains("past its timeout-minutes"), "{log}");
    assert_eq!(out.state, "failure");
}

#[test]
fn hashing_files() {
    let root = temp();
    std::fs::create_dir_all(root.join("a")).unwrap();
    std::fs::write(root.join("a/Cargo.lock"), "x").unwrap();
    let h = hash_files(&root, &["**/Cargo.lock".into()]);
    assert_eq!(h.len(), 64);
    assert_eq!(hash_files(&root, &["*.none".into()]), "");
    let _ = std::fs::remove_dir_all(root);
    assert_eq!(
        split_uses("actions/setup-node@v4"),
        Some(("actions/setup-node".into(), "v4".into(), String::new()))
    );
    assert_eq!(
        split_uses("github/codeql-action/init@v3"),
        Some(("github/codeql-action".into(), "v3".into(), "init".into()))
    );
    assert!(split_uses("../x@v1").is_none());
}
