use alloc::{format, string::ToString};

use super::Written;
use crate::Kind;

fn at(text: &str) -> Written {
    Written::new(Kind::Workflow, text)
}

/// A step written into a job that is otherwise whole.
fn step(text: &str) -> Written {
    at(&format!(
        "on: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - {text}"
    ))
}

#[test]
fn a_file_starts_with_the_keys_of_a_workflow() {
    let top = at("|");
    assert_eq!(top.names(), ["name", "on", "env", "defaults", "jobs"]);
    assert_eq!(top.writes("jobs").as_deref(), Some("jobs:\n  ${1}"));
    assert_eq!(top.writes("name").as_deref(), Some("name: ${1}"));
}

#[test]
fn a_job_offers_what_it_does_not_have_yet() {
    let job = at("jobs:\n  build:\n    runs-on: x\n    st|\n    env:\n      A: 1\n");
    assert!(job.has("steps") && job.has("strategy") && job.has("needs"));
    assert!(!job.has("runs-on") && !job.has("env"));
    assert_eq!(job.replaced().as_deref(), Some("st"));
    assert_eq!(job.writes("steps").as_deref(), Some("steps:\n  - ${1}"));
}

#[test]
fn a_blank_line_is_read_by_its_indentation() {
    assert!(at("on:\n  push:\n    |").has("branches"));
    assert!(at("on:\n  push:\n  |").has("workflow_dispatch"));
    assert!(at("on:\n  push:\n|").has("jobs"));
}

#[test]
fn a_step_offers_its_keys_behind_the_dash() {
    let step = step("|");
    assert!(step.has("uses") && step.has("run"));
    assert_eq!(step.writes("with").as_deref(), Some("with:\n    ${1}"));
}

#[test]
fn a_key_with_its_colon_is_only_renamed() {
    assert_eq!(
        at("jobs:\n  a:\n    ne|: x\n").writes("needs").as_deref(),
        Some("needs")
    );
}

#[test]
fn values_come_from_what_mesh_ci_knows() {
    assert_eq!(at("on: |").names(), ["push", "workflow_dispatch"]);
    assert_eq!(at("on: [push, |]").names(), ["push", "workflow_dispatch"]);
    assert!(at("jobs:\n  a:\n    runs-on: |").has("losos-desktop"));
    assert_eq!(step("continue-on-error: t|").names(), ["true", "false"]);
    assert_eq!(step("name: |").offers().len(), 0);
}

#[test]
fn needs_offers_the_other_jobs() {
    let job = at("jobs:\n  a:\n    steps: []\n  b:\n    needs: |\n  c:\n    steps: []\n");
    assert_eq!(job.names(), ["a", "c"]);
}

#[test]
fn with_takes_what_the_action_takes() {
    let with = step("uses: actions/upload-artifact@v4\n        with:\n          |");
    assert_eq!(with.names(), ["name", "path", "if-no-files-found"]);
    let named = step("uses: losos/nix-build@v1\n        with:\n          fla|ke: .#site\n");
    assert_eq!(named.hover().unwrap_or_default().0, "flake: text");
    assert_eq!(
        step("uses: some/action@v1\n        with:\n          |")
            .offers()
            .len(),
        0
    );
}

#[test]
fn keys_and_words_say_what_they_are() {
    let needs = at("jobs:\n  a:\n    ne|eds: [b]\n").hover();
    let about = "yamlHelp.workflow.Job.needs".to_string();
    assert_eq!(
        needs,
        Some(("needs: jobs | jobs[]".to_string(), Some(about)))
    );
    let action = step("uses: actions/check|out@v5").hover();
    let about = "yamlHelp.workflow.Action.actions/checkout".to_string();
    assert_eq!(
        action,
        Some(("actions/checkout@v5".to_string(), Some(about)))
    );
    let unused = at("per|missions: read-all\n").hover().unwrap_or_default();
    assert_eq!(unused.1.as_deref(), Some("yamlHelp.unused"));
    assert_eq!(step("run: ec|ho").hover(), None);
}
