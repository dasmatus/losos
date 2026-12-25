use super::*;
use crate::runner::sandbox::{Exec, Inside, Limits};
use alloc::format;
use alloc::string::String;
use core::time::Duration;
use serde_json::{json, Value};

/// A job's folders and limits, for its project to borrow.
struct Fixture {
    name: String,
    mounts: Mounts,
    inside: Inside,
    limits: Limits,
}

impl Fixture {
    fn new() -> Fixture {
        Fixture {
            name: Names::of_job("job-1"),
            mounts: Mounts::build()
                .workspace("/work/workspace".into())
                .temp("/work/temp".into())
                .actions("/work/actions".into())
                .home("/work/home".into())
                .agent("/work/agent".into())
                .done(),
            inside: Inside::container(),
            limits: Limits::new("2g".into(), "1.5".into()),
        }
    }

    fn project(&self, store: bool) -> Project<'_> {
        Project::build()
            .name(&self.name)
            .mounts(&self.mounts)
            .inside(&self.inside)
            .limits(&self.limits)
            .store(store)
            .done()
    }
}

#[test]
fn compose_takes_dollars_as_they_are() {
    let document = Project::literal(json!({
        "services": { "action": {
            "command": ["-c", "echo in $PWD"],
            "environment": { "TOKEN": "a$b", "N": 3 },
        }},
    }));
    let action = &document["services"]["action"];
    assert_eq!(action["command"][1], "echo in $$PWD");
    assert_eq!(action["environment"]["TOKEN"], "a$$b");
    assert_eq!(action["environment"]["N"], 3);
}

#[test]
fn names_are_short_stable_and_ours() {
    let name = Names::of_job("job-0123-abc");
    assert_eq!(name, Names::of_job("job-0123-abc"));
    assert_ne!(name, Names::of_job("job-0123-abd"));
    assert!(name.starts_with("lci-") && name.len() == 14);
    assert_eq!(Names::label("Postgres DB!"), "postgres-db-");
}

#[test]
fn the_job_and_its_services_share_a_network() {
    let fixture = Fixture::new();
    let services = json!({
        "postgres": {
            "image": "postgres:16",
            "env": { "POSTGRES_PASSWORD": "x" },
            "options": "--health-cmd pg_isready --health-retries 5"
        },
        "nothing": { "image": "" }
    });
    let container = json!({ "env": { "CI": true } });
    let spec = JobSpec::build()
        .image("localhost/losos-ci-base:abc")
        .container(&container)
        .services(&services)
        .done();
    let compose = fixture.project(false).job(&spec, &mut |_| {});
    let name = &fixture.name;
    assert_eq!(compose["name"], json!(name));
    assert_eq!(compose["x-podman"]["in_pod"], false);
    let job = &compose["services"]["job"];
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
        .any(|volume| volume.as_str().unwrap().ends_with(":/github/losos-ci")));
    let database = &compose["services"]["s-postgres"];
    assert_eq!(database["network_mode"], "service:job");
    assert_eq!(
        database["container_name"],
        json!(format!("{name}-s-postgres"))
    );
    assert_eq!(database["healthcheck"]["retries"], 5);
    assert_eq!(database["environment"]["POSTGRES_PASSWORD"], "x");
    assert!(compose["services"].get("s-nothing").is_none());
}

#[test]
fn an_action_runs_in_the_job_s_network_without_its_path() {
    let fixture = Fixture::new();
    let env = [
        ("PATH".into(), "/bin".into()),
        ("INPUT_WHO".into(), "mesh".into()),
    ]
    .into_iter()
    .collect();
    let argv = ["hi".into()];
    let exec = Exec::build()
        .argv(&argv)
        .env(&env)
        .cwd("/github/workspace")
        .timeout(Duration::from_secs(1))
        .done();
    let build = Build::build()
        .tag("localhost/a1".into())
        .context("/work/actions/x".into())
        .dockerfile("Dockerfile".into())
        .done();
    let run = |image| {
        ActionRun::build()
            .container("lci-1-a1")
            .image(image)
            .entrypoint(Some(""))
            .build(Some(&build))
            .log_file("/work/lci/a1.log")
            .done()
    };
    let compose = fixture.project(true).action(&run("localhost/a1"), &exec);
    let action = &compose["services"]["action"];
    assert_eq!(
        action["build"],
        json!({ "context": "/work/actions/x", "dockerfile": "Dockerfile" })
    );
    assert_eq!(
        action["network_mode"],
        json!(format!("container:{}-job", fixture.name))
    );
    assert_eq!(action["environment"], json!({ "INPUT_WHO": "mesh" }));
    assert_eq!(action["command"], json!(["hi"]));
    assert_eq!(action.get("entrypoint"), None::<&Value>);
    assert_eq!(action["volumes"][4], "/nix/store:/nix/store:O");
    assert_eq!(action["logging"]["options"]["path"], "/work/lci/a1.log");
    let other = fixture.project(true).action(&run("alpine:3"), &exec);
    assert!(other["services"]["action"].get("build").is_none());
}

#[test]
fn a_sweep_touches_only_the_jobs_containers() {
    let listed = "lci-0011223344-job\n  postgres\n lci-0011223344-a1 \nmy-lci-x\n";
    assert_eq!(
        Names::of_jobs(listed).collect::<alloc::vec::Vec<_>>(),
        ["lci-0011223344-job", "lci-0011223344-a1"]
    );
    assert_eq!(Names::action(2), "a2");
    assert_eq!(Names::image("lci-0", 2), "localhost/lci-0-a2");
}
