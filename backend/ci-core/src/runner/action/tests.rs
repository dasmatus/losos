use super::*;

fn object(value: &Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn inputs_are_given_or_default_or_missing() {
    let manifest = json!({ "inputs": {
        "who": { "required": true },
        "how": { "default": "hello ${{ github.actor }}" },
        "lost": { "required": true },
        "quiet": {},
    }});
    let contexts = object(&json!({ "github": { "actor": "matus" } }));
    let with = object(&json!({ "who": "mesh", "extra": 3 }));
    let (inputs, missing) = Inputs::collect(&manifest, &with, &Scope::new(&contexts));
    assert_eq!(missing, ["lost"]);
    assert_eq!(
        Value::Object(inputs.clone()),
        json!({ "who": "mesh", "how": "hello matus", "lost": "", "quiet": "", "extra": "3" })
    );
    let mut env = Inputs::env("a/b@v1", "/x", &inputs, &BTreeMap::new());
    assert_eq!(env["INPUT_HOW"], "hello matus");
    assert_eq!(env["GITHUB_ACTION_REPOSITORY"], "a/b");
    assert_eq!(env["GITHUB_ACTION_REF"], "v1");
    Inputs::forget(&mut env);
    assert_eq!(env.len(), 3);
    assert_eq!(Inputs::variable("my input"), "INPUT_MY_INPUT");
}

#[test]
fn a_docker_step_s_args_are_no_inputs() {
    let with = object(&json!({ "args": "-c x", "entrypoint": "/bin/sh", "who": 1 }));
    let env = Inputs::docker_env(&with, &BTreeMap::new());
    assert_eq!(env.len(), 1);
    assert_eq!(env["INPUT_WHO"], "1");
}

#[test]
fn a_manifest_says_how_it_runs() {
    let using = |name: &str| Manifest(&json!({ "runs": { "using": name } })).using();
    assert_eq!(using("node20"), Ok(Using::Node));
    assert_eq!(using("Composite"), Ok(Using::Composite));
    assert_eq!(using("docker"), Ok(Using::Docker));
    assert_eq!(using("Ruby"), Err("ruby".into()));
    assert_eq!(Manifest(&json!({})).using(), Err(String::new()));
    assert_eq!(Manifest(&json!({})).post_condition(), "always()");
}

#[test]
fn a_manifest_s_values_are_filled_in() {
    let contexts = object(&json!({ "inputs": { "who": "mesh" } }));
    let scope = Scope::new(&contexts);
    let manifest = json!({
        "outputs": { "said": { "value": "${{ inputs.who }}" }, "none": {} },
        "runs": { "args": ["hi ${{ inputs.who }}", 2], "env": { "WHO": "${{ inputs.who }}" } },
    });
    let manifest = Manifest(&manifest);
    assert_eq!(
        Value::Object(manifest.outputs(&scope)),
        json!({ "said": "mesh", "none": "" })
    );
    assert_eq!(manifest.args(&scope), ["hi mesh", "2"]);
    let mut env = BTreeMap::new();
    manifest.add_env(&mut env, &scope);
    assert_eq!(env["WHO"], "mesh");
    assert_eq!(manifest.steps().first(), None);
}
