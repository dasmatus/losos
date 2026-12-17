//! Tests of a job's containers, steps and agent.

use super::*;

#[test]
fn the_job_and_its_services_share_a_network() {
    let root = temp("compose");
    let p = pm(&root);
    let services = json!({
        "postgres": {
            "image": "postgres:16",
            "env": { "POSTGRES_PASSWORD": "x" },
            "options": "--health-cmd pg_isready --health-retries 5"
        },
        "nothing": { "image": "" }
    });
    let c = p.job_compose(
        "localhost/losos-ci-base:abc",
        &json!({ "env": { "CI": true } }),
        &services,
        &mut |_| {},
    );
    let name = job_name("job-1");
    assert_eq!(c["name"], json!(name));
    assert_eq!(c["x-podman"]["in_pod"], false);
    let job = &c["services"]["job"];
    assert_eq!(job["container_name"], json!(format!("{name}-job")));
    assert_eq!(
        job["entrypoint"],
        json!(["/bin/sh", "/github/losos-ci/agent.sh"])
    );
    assert_eq!(job["environment"]["CI"], "true");
    assert_eq!(job["environment"]["HOME"], "/github/home");
    assert_eq!(job["extra_hosts"], json!(["postgres:127.0.0.1"]));
    assert_eq!(job["mem_limit"], "2g");
    assert!(job["volumes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v.as_str().unwrap().ends_with(":/github/losos-ci")));
    let db = &c["services"]["s-postgres"];
    assert_eq!(db["network_mode"], "service:job");
    assert_eq!(db["container_name"], json!(format!("{name}-s-postgres")));
    assert_eq!(db["healthcheck"]["retries"], 5);
    assert_eq!(db["environment"]["POSTGRES_PASSWORD"], "x");
    assert!(c["services"].get("s-nothing").is_none());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_step_is_a_script_with_its_env_quoted() {
    let env: BTreeMap<String, String> = [
        ("A".to_string(), "it's".to_string()),
        ("bad name".to_string(), "x".to_string()),
    ]
    .into_iter()
    .collect();
    let argv = vec![
        "bash".to_string(),
        "-e".to_string(),
        "/x/step 1.sh".to_string(),
    ];
    let s = step_script(&Exec {
        argv: &argv,
        env: &env,
        cwd: "/github/workspace",
        timeout: Duration::from_secs(1),
    });
    assert_eq!(
        s,
        "cd -- '/github/workspace' || exit 1\nexport A='it'\\''s'\nexec 'bash' '-e' '/x/step 1.sh'\n"
    );
}

#[test]
fn k8s_file_lines_join_their_parts() {
    let mut got = Vec::new();
    let mut partial = String::new();
    k8s_lines(
        "2026-10-21T10:00:00Z stdout P hel\n2026-10-21T10:00:00Z stdout F lo\n2026-10-21T10:00:01Z stderr F two words",
        &mut partial,
        &mut |l| got.push(l.to_string()),
    );
    assert_eq!(got, ["hello", "two words"]);
    assert!(noise(&"a".repeat(64)));
    assert!(!noise("Pulling postgres:16"));
}

/// The agent, run by a real sh against a real directory: steps in order,
/// output and codes beside them, a cancelled step ended.
#[test]
fn the_agent_runs_steps_and_cancels_them() {
    let root = temp("agent");
    let d = root.join("losos-ci");
    std::fs::create_dir_all(d.join("steps/1")).unwrap();
    std::fs::create_dir_all(d.join("steps/2")).unwrap();
    let script = AGENT.replace("d=/github/losos-ci", &format!("d={}", d.display()));
    // `kill -1` would reach every process of the test's user; the agent
    // is pid 1 of its container only in a container.
    let script = script
        .replace("kill -TERM -1", "kill -TERM \"$pid\"")
        .replace("kill -KILL -1", "kill -KILL \"$pid\"");
    std::fs::write(d.join("agent.sh"), script).unwrap();
    let mut agent = Command::new("sh").arg(d.join("agent.sh")).spawn().unwrap();
    std::fs::write(d.join("steps/1/run.sh"), "echo one; echo two >&2; exit 3\n").unwrap();
    std::fs::write(d.join("steps/1/ready"), "").unwrap();
    let wait = |p: PathBuf| {
        let t = Instant::now();
        while !p.exists() {
            assert!(t.elapsed() < Duration::from_secs(20), "{}", p.display());
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    wait(d.join("steps/1/code"));
    assert_eq!(
        std::fs::read_to_string(d.join("steps/1/code")).unwrap(),
        "3"
    );
    assert_eq!(
        std::fs::read_to_string(d.join("steps/1/log")).unwrap(),
        "one\ntwo\n"
    );
    assert!(d.join("path").exists());
    std::fs::write(d.join("steps/2/run.sh"), "exec sleep 30\n").unwrap();
    std::fs::write(d.join("steps/2/ready"), "").unwrap();
    std::thread::sleep(Duration::from_millis(500));
    std::fs::write(d.join("steps/2/cancel"), "").unwrap();
    wait(d.join("steps/2/code"));
    assert_ne!(
        std::fs::read_to_string(d.join("steps/2/code")).unwrap(),
        "0"
    );
    std::fs::write(d.join("done"), "").unwrap();
    let t = Instant::now();
    while agent.try_wait().unwrap().is_none() {
        assert!(t.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn recipes_stay_in_the_workspace_and_keys_are_hex() {
    let root = temp("recipe");
    let dirs = Dirs::new(&root).unwrap();
    let tool = Tool {
        bin: "/nonexistent/pm".into(),
        config: root.clone(),
    };
    let r = |recipe: &str, trust: &[&str], command: &str| Recipe {
        tool: &tool,
        dirs: &dirs,
        command: command.into(),
        recipe: recipe.into(),
        permissive: false,
        trust: trust.iter().map(std::string::ToString::to_string).collect(),
    };
    let go = |x: Recipe<'_>| x.run(Duration::from_secs(1), &|| false, &mut |_| {});
    assert!(go(r("../etc/x.rhai", &[], "build")).is_err());
    assert!(go(r("/etc/x.rhai", &[], "build")).is_err());
    assert!(go(r("x.rhai", &["zz"], "build")).is_err());
    assert!(go(r("x.rhai", &[], "install")).is_err());
    // A good request gets as far as starting pm.
    let key = "ab".repeat(32);
    let e = go(r("pkg/build.rhai", &[&key], "build")).unwrap_err();
    assert!(format!("{e:#}").contains("starting the step"), "{e:#}");
    assert!(root
        .join("pm-config/pm/trusted")
        .join(format!("{key}.pub"))
        .exists());
    std::fs::write(dirs.workspace.join("a.cpkg"), "").unwrap();
    assert_eq!(archives(&dirs.workspace), ["a.cpkg"]);
    let _ = std::fs::remove_dir_all(root);
}
