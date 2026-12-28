use super::*;

#[test]
fn a_step_finds_github_s_variables() {
    let payload = json!({
        "env": { "WHO": "${{ github.repository }}", "BAD": "${{ nope(" },
        "contexts": { "github": { "sha": "abc", "repository": "matus/site", "run_id": 7 } },
    });
    let contexts = Contexts {
        payload: &payload,
        runner_name: "box-1",
        inside: &Inside::container(),
    };
    let mut env = contexts.default_env();
    assert_eq!(env.len(), 32);
    assert_eq!(env["GITHUB_SHA"], "abc");
    assert_eq!(env["GITHUB_RUN_ID"], "7");
    assert_eq!(env["GITHUB_HEAD_REF"], "");
    assert_eq!(env["GITHUB_EVENT_PATH"], "/github/runner_temp/_event.json");
    assert_eq!(env["RUNNER_TOOL_CACHE"], "/github/home/toolcache");
    let base = contexts.base(true);
    assert_eq!(base["job"]["status"], "failure");
    assert_eq!(base["runner"]["name"], "box-1");
    let wrong = contexts.add_job_env(&mut env, &Scope::new(&base));
    assert_eq!(env["WHO"], "matus/site");
    assert_eq!(wrong.len(), 1);
    assert!(wrong[0].starts_with("env.BAD: "), "{wrong:?}");
}
