use super::*;
use alloc::{format, string::String, vec::Vec};

/// The base image and its archive the tests plan with.
fn base() -> (&'static str, &'static str) {
    (
        "localhost/losos-ci-base:abc",
        "/nix/store/x-docker-image-losos-ci-base.tar.gz",
    )
}

fn lines(request: ContainerRequest) -> Vec<String> {
    plan(request, true, Some(base()))
        .unwrap()
        .iter()
        .map(|s| {
            core::iter::once(s.run.program.as_str())
                .chain(s.run.args.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

#[test]
fn root_is_refused() {
    for request in [
        ContainerRequest::List,
        ContainerRequest::Start("lci-1-job".into()),
        ContainerRequest::Up("/w/lci-1.yml".into()),
    ] {
        assert!(plan(request, false, Some(base())).is_err());
    }
}

#[test]
fn other_containers_and_files_are_refused() {
    for request in [
        ContainerRequest::Start("example".into()),
        ContainerRequest::Status("web".into()),
        ContainerRequest::Remove("losos-app-x".into()),
        ContainerRequest::Up("/home/x/compose.yml".into()),
        ContainerRequest::Down("/w/lci-1.yaml".into()),
        ContainerRequest::Up("/w/lci-1.other.yml".into()),
    ] {
        assert!(
            plan(request.clone(), true, Some(base())).is_err(),
            "{request:?}"
        );
    }
}

#[test]
fn a_job_loads_the_base_image_unless_it_is_there() {
    let steps = plan(
        ContainerRequest::Up("/w/lci-1.yml".into()),
        true,
        Some(base()),
    )
    .unwrap();
    assert_eq!(steps.len(), 2);
    assert_eq!(
        steps[0].run.args,
        [
            "load",
            "--quiet",
            "--input",
            "/nix/store/x-docker-image-losos-ci-base.tar.gz"
        ]
    );
    let unless = steps[0].unless.as_ref().unwrap();
    assert_eq!(
        unless.args,
        ["image", "exists", "localhost/losos-ci-base:abc"]
    );
    assert_eq!(
        lines(ContainerRequest::Up("/w/lci-1.yml".into()))[1],
        "podman-compose --file /w/lci-1.yml up --detach"
    );
    let undo = steps[1].undo.as_ref().unwrap();
    assert_eq!(undo.args, ["--file", "/w/lci-1.yml", "down"]);
    // Without a base image nothing is loaded.
    let bare = plan(ContainerRequest::Up("/w/lci-1.yml".into()), true, None).unwrap();
    assert_eq!(bare.len(), 1);
}

#[test]
fn an_action_loads_nothing_and_leaves_no_image() {
    assert_eq!(
        lines(ContainerRequest::Up("/w/lci-1-a2.action.yml".into())),
        ["podman-compose --file /w/lci-1-a2.action.yml up --detach"]
    );
    assert_eq!(
        lines(ContainerRequest::Down("/w/lci-1-a2.action.yml".into())),
        ["podman-compose --file /w/lci-1-a2.action.yml down --rmi local"]
    );
    // The job's own image is the base image: never removed.
    assert_eq!(
        lines(ContainerRequest::Down("/w/lci-1.yml".into())),
        ["podman-compose --file /w/lci-1.yml down"]
    );
}

#[test]
fn status_tells_the_exit_code_and_the_health() {
    assert_eq!(
        lines(ContainerRequest::Status("lci-1-s-db".into())),
        [format!(
            "podman inspect --type container --format {STATUS} -- lci-1-s-db"
        )]
    );
    assert!(STATUS.contains(".State.ExitCode"));
    assert!(STATUS.contains("{{if .State.Health}}"));
}

#[test]
fn every_program_is_a_launcher() {
    for request in [
        ContainerRequest::List,
        ContainerRequest::Version,
        ContainerRequest::Up("/w/lci-1.yml".into()),
        ContainerRequest::Down("/w/lci-1-a1.action.yml".into()),
        ContainerRequest::Stop("lci-1-job".into()),
        ContainerRequest::Remove("lci-1-a1".into()),
    ] {
        for s in plan(request, true, Some(base())).unwrap() {
            assert!(LAUNCHERS.contains(&s.run.program.as_str()));
            for l in [&s.when, &s.unless, &s.undo].into_iter().flatten() {
                assert!(LAUNCHERS.contains(&l.program.as_str()));
            }
        }
    }
}
