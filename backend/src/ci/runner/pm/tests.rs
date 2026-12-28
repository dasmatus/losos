//! Tests of the agent under a real sh and of a recipe's run.

use super::*;

fn temp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("losos-ci-pm-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// The agent, run by a real sh against a real directory: steps in order,
/// output and codes beside them, a cancelled step ended.
#[test]
fn the_agent_runs_steps_and_cancels_them() {
    let root = temp("agent");
    let d = root.join("losos-ci");
    std::fs::create_dir_all(d.join("steps/1")).unwrap();
    std::fs::create_dir_all(d.join("steps/2")).unwrap();
    let script = Agent::script().replace("d=/github/losos-ci", &format!("d={}", d.display()));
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
    let go = |recipe: &str, trust: &[&str], command: &str| {
        let request = Request::build()
            .command(command.into())
            .recipe(recipe.into())
            .permissive(false)
            .trust(trust.iter().map(std::string::ToString::to_string).collect())
            .done();
        let recipe = Recipe {
            tool: &tool,
            dirs: &dirs,
            request: &request,
        };
        recipe.run(Duration::from_secs(1), &|| false, &mut |_| {})
    };
    assert!(go("../etc/x.rhai", &[], "build").is_err());
    assert!(go("/etc/x.rhai", &[], "build").is_err());
    assert!(go("x.rhai", &["zz"], "build").is_err());
    assert!(go("x.rhai", &[], "install").is_err());
    // A good request gets as far as starting pm.
    let key = "ab".repeat(32);
    let e = go("pkg/build.rhai", &[&key], "build").unwrap_err();
    assert!(format!("{e:#}").contains("starting the step"), "{e:#}");
    assert!(root
        .join("pm-config/pm/trusted")
        .join(format!("{key}.pub"))
        .exists());
    std::fs::write(dirs.workspace().join("a.cpkg"), "").unwrap();
    assert_eq!(archives(dirs.workspace()), ["a.cpkg"]);
    let _ = std::fs::remove_dir_all(root);
}
