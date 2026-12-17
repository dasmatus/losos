//! A pm plugin, not a lososd one: it runs Mesh CI's job containers for
//! `pm container`, with rootless Podman, as the `shared` user.
//!
//! The Mesh CI runner (`losos-ci runner`, backend/src/ci/runner/) starts and
//! stops every container of a job through pm, and pm asks this plugin what to
//! run. It is the only plugin in the runner's own pm configuration, so it is
//! the one that manages containers there. Like pm's own podman plugin it only
//! writes command lines: it runs in pm's metered WebAssembly sandbox, whose
//! one import is `log`, and pm runs nothing but [`LAUNCHERS`].
//!
//! What it adds to pm's podman plugin is what a CI job needs, and a fence:
//!
//! * It answers for Mesh CI's containers alone, the ones named `lci-…`, and
//!   for compose files named `lci-….yml`. Anything else is refused, so the
//!   runner's pm cannot touch another container of the user.
//! * Before a job's compose file goes up, LosOS's own base image is loaded
//!   from the Nix store unless Podman already has it, so a job that names no
//!   image never pulls one.
//! * A container's status is its state, then its exit code once it has
//!   exited, then its health when it has a health check: `exited 1`,
//!   `running healthy`. The runner waits on services and on container
//!   actions by it.
//! * A compose file whose name ends `.action.yml` is a container action run
//!   once: taking it down also removes the image built for it.
//!
//! Root's requests are refused, so no job runs with the whole system's
//! privilege.

use losos_pm_ci_wit::{
    ContainerPlace, ContainerRequest, Grant, Guest, Launch, Machine, MachineStep, Manifest,
    SourceFile, Verdict,
};

/// Every program the plugin may have pm run.
pub const LAUNCHERS: [&str; 2] = ["podman", "podman-compose"];

/// What every Mesh CI container and compose file is named after.
pub const PREFIX: &str = "lci-";

/// The image jobs run in unless they name one, and its archive in the store,
/// as nix/packages.nix builds the plugin. Without them nothing is loaded.
const BASE_IMAGE: Option<&str> = option_env!("LOSOS_CI_BASE_IMAGE");
const BASE_ARCHIVE: Option<&str> = option_env!("LOSOS_CI_BASE_ARCHIVE");

struct MeshCi;

impl Guest for MeshCi {
    fn describe() -> Manifest {
        Manifest {
            name: "losos-ci".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            summary: "Runs LosOS Mesh CI's job containers with rootless Podman".into(),
            hooks: Vec::new(),
            grants_at_most: Vec::new(),
            source_extensions: Vec::new(),
            symbols: Vec::new(),
        }
    }

    // It classifies nothing and scans nothing: `hooks` is empty, so pm never
    // calls these, but every world still exports them.
    fn classify_command(_command: String) -> Option<Verdict> {
        None
    }

    fn scan_source(_file: SourceFile) -> Vec<Grant> {
        Vec::new()
    }

    fn launchers() -> Vec<String> {
        LAUNCHERS.map(Into::into).to_vec()
    }

    fn container_plan(
        request: ContainerRequest,
        place: ContainerPlace,
    ) -> Result<Vec<MachineStep>, String> {
        plan(request, place.rootless, BASE_IMAGE.zip(BASE_ARCHIVE))
    }

    fn launch_machine(_machine: Machine) -> Result<Option<Launch>, String> {
        Ok(None)
    }
}

losos_pm_ci_wit::export!(MeshCi);

/// The steps for `request`. `base` is the base image and its archive.
///
/// # Errors
/// Why the request cannot be planned or read.
pub fn plan(
    request: ContainerRequest,
    rootless: bool,
    base: Option<(&str, &str)>,
) -> Result<Vec<MachineStep>, String> {
    if !rootless {
        return Err("Mesh CI's containers run rootless, as the shared user, never as root".into());
    }
    Ok(match request {
        ContainerRequest::List => vec![step(
            "list Mesh CI's containers",
            podman(&[
                "ps",
                "--all",
                "--filter",
                "name=^lci-",
                "--format",
                "{{.Names}}",
            ]),
        )],
        ContainerRequest::Status(name) => vec![step(
            &format!("tell the state of {}", ours(&name)?),
            podman(&[
                "inspect",
                "--type",
                "container",
                "--format",
                STATUS,
                "--",
                &name,
            ]),
        )],
        ContainerRequest::Ports(name) => vec![step(
            &format!("list the ports of {}", ours(&name)?),
            podman(&["port", "--", &name]),
        )],
        ContainerRequest::Up(file) => {
            let kind = compose_kind(&file)?;
            let mut steps = Vec::new();
            if let (Kind::Job, Some((image, archive))) = (kind, base) {
                steps.push(MachineStep {
                    summary: format!("load {image}"),
                    run: podman(&["load", "--quiet", "--input", archive]),
                    when: None,
                    unless: Some(podman(&["image", "exists", image])),
                    undo: None,
                });
            }
            steps.push(MachineStep {
                summary: format!("start what {file} describes"),
                run: compose(&file, &["up", "--detach"]),
                when: None,
                unless: None,
                undo: Some(compose(&file, &["down"])),
            });
            steps
        }
        ContainerRequest::Create(file) => {
            compose_kind(&file)?;
            vec![step(
                &format!("make what {file} describes"),
                compose(&file, &["up", "--no-start"]),
            )]
        }
        ContainerRequest::Down(file) => {
            let down: &[&str] = match compose_kind(&file)? {
                Kind::Job => &["down"],
                // Its image was built for this one run, or pulled for it.
                Kind::Action => &["down", "--rmi", "local"],
            };
            vec![step(
                &format!("remove what {file} describes"),
                compose(&file, down),
            )]
        }
        ContainerRequest::Start(name) => action("start", &name)?,
        ContainerRequest::Stop(name) => action("stop", &name)?,
        ContainerRequest::Pause(name) => action("pause", &name)?,
        ContainerRequest::Unpause(name) => action("unpause", &name)?,
        ContainerRequest::Remove(name) => vec![step(
            &format!("remove {}", ours(&name)?),
            podman(&["container", "rm", "--force", "--", &name]),
        )],
        ContainerRequest::Version => vec![
            step("tell Podman's version", podman(&["--version"])),
            step(
                "tell podman-compose's version",
                launch("podman-compose", &["--version"]),
            ),
        ],
    })
}

/// `running`, `exited 3`, `running healthy`: the state, the exit code once
/// there is one, the health when there is a check.
pub const STATUS: &str = "{{.State.Status}}\
    {{if eq .State.Status \"exited\"}} {{.State.ExitCode}}{{end}}\
    {{if .State.Health}} {{.State.Health.Status}}{{end}}";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `lci-<job>.yml`: the job's container and its services.
    Job,
    /// `lci-<job>-a<n>.action.yml`: a container action, run once.
    Action,
}

/// `name` if it is one of Mesh CI's containers.
fn ours(name: &str) -> Result<&str, String> {
    if name.starts_with(PREFIX) {
        Ok(name)
    } else {
        Err(format!(
            "{name} is not a Mesh CI container: this plugin answers for lci-… alone"
        ))
    }
}

/// What a compose file is, by its name.
///
/// # Errors
/// Why the request cannot be planned or read.
pub fn compose_kind(file: &str) -> Result<Kind, String> {
    let name = file.rsplit('/').next().unwrap_or(file);
    let refuse =
        || format!("{file} is not a Mesh CI compose file: this plugin answers for lci-….yml alone");
    if !name.starts_with(PREFIX) {
        return Err(refuse());
    }
    if name.ends_with(".action.yml") {
        Ok(Kind::Action)
    } else if name
        .strip_suffix(".yml")
        .is_some_and(|stem| !stem.contains('.'))
    {
        Ok(Kind::Job)
    } else {
        Err(refuse())
    }
}

fn action(verb: &str, name: &str) -> Result<Vec<MachineStep>, String> {
    Ok(vec![step(
        &format!("{verb} {}", ours(name)?),
        podman(&["container", verb, "--", name]),
    )])
}

fn podman(args: &[&str]) -> Launch {
    launch("podman", args)
}

/// podman-compose on `file`, by the absolute path pm gave: pm runs every step
/// in a directory of its own.
fn compose(file: &str, args: &[&str]) -> Launch {
    let mut all = vec!["--file", file];
    all.extend_from_slice(args);
    launch("podman-compose", &all)
}

fn step(summary: &str, run: Launch) -> MachineStep {
    MachineStep {
        summary: summary.into(),
        run,
        when: None,
        unless: None,
        undo: None,
    }
}

fn launch(program: &str, args: &[&str]) -> Launch {
    Launch {
        program: program.into(),
        args: args.iter().map(|&arg| arg.into()).collect(),
        files: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
