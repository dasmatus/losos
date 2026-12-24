use super::*;
use alloc::string::ToString;

fn contexts() -> Map<String, Value> {
    let contexts = json!({ "matrix": { "n": 2, "slow": true }, "env": { "A": "1" } });
    contexts.as_object().unwrap().clone()
}

#[test]
fn a_step_is_named_after_what_it_does() {
    let contexts = contexts();
    let scope = Scope::new(&contexts);
    let title = |step: Value| Step(&step).title(3, &scope);
    assert_eq!(title(json!({ "name": "go ${{ matrix.n }}" })), "go 2");
    assert_eq!(title(json!({ "name": "go ${{ (" })), "go ${{ (");
    assert_eq!(title(json!({ "run": "make \nmake test" })), "Run make");
    assert_eq!(title(json!({ "uses": "a/b@v1" })), "Run a/b@v1");
    assert_eq!(title(json!({})), "Step 4");
    assert_eq!(Step(&json!({})).id(3), "__3");
}

#[test]
fn a_step_s_env_sees_the_job_s() {
    let contexts = contexts();
    let scope = Scope::new(&contexts);
    let outer = [("A".to_string(), "job".to_string())].into_iter().collect();
    let set = [("B".to_string(), "file".to_string())]
        .into_iter()
        .collect();
    let step = json!({ "env": { "C": "${{ env.A }}-${{ env.B }}", "N": 3 } });
    let env = Step(&step).env(&outer, &set, &scope).unwrap();
    assert_eq!(env["C"], "job-file");
    assert_eq!(env["N"], "3");
    let step = json!({ "env": { "C": "${{ nope(" } });
    let why = Step(&step).env(&outer, &set, &scope).unwrap_err();
    assert!(why.starts_with("env.C: "), "{why}");
}

#[test]
fn a_timeout_stays_between_a_second_and_six_hours() {
    let contexts = contexts();
    let scope = Scope::new(&contexts);
    let timeout = |value: Value| Step(&json!({ "timeout-minutes": value })).timeout(&scope);
    assert_eq!(timeout(json!(0.01)), Duration::from_secs(1));
    assert_eq!(timeout(json!("${{ matrix.n }}")), Duration::from_mins(2));
    assert_eq!(timeout(json!(9999)), Duration::from_hours(6));
    assert_eq!(Step(&json!({})).timeout(&scope), Duration::from_hours(6));
}

#[test]
fn a_step_runs_in_the_workspace_unless_it_says_where() {
    let contexts = contexts();
    let scope = Scope::new(&contexts);
    let defaults = json!({ "run": { "working-directory": "app" } });
    let cwd = |step: Value, defaults: &Value| Step(&step).cwd("/ws", defaults, &scope);
    assert_eq!(cwd(json!({}), &json!({})), "/ws");
    assert_eq!(cwd(json!({}), &defaults), "/ws/app");
    let own = json!({ "working-directory": "/tmp" });
    assert_eq!(cwd(own, &defaults), "/tmp");
}

#[test]
fn a_failure_the_step_may_have_does_not_count() {
    let contexts = contexts();
    let scope = Scope::new(&contexts);
    let step = json!({ "continue-on-error": "${{ matrix.slow }}" });
    assert!(Step(&step).may_fail(&scope));
    assert!(!Step(&json!({})).may_fail(&scope));
    let failed = StepResult::of(State::Failure);
    assert_eq!(failed.conclusion(true), State::Success);
    assert_eq!(failed.conclusion(false), State::Failure);
    assert_eq!(
        StepResult::of(State::Cancelled).conclusion(true),
        State::Cancelled
    );
}
