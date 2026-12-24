//! A job's containers, through pm (github.com/losos-project/pm).
//!
//! The runner starts and stops nothing itself. Every container of a job is
//! described in a compose file and handed to `pm container`, which asks
//! Mesh CI's pm plugin (backend/plugins/pm-ci/) what to run and runs it, as
//! the `shared` user, rootless. The plugin answers only for containers named
//! `lci-…`, so this is the whole of what the runner's pm can touch.
//!
//! One job is one compose file, `lci-<job>.yml`:
//!
//! * `job`, the container the steps run in, on a network of its own. Its
//!   entrypoint is [`Agent::script`], a small shell loop that runs the steps the
//!   runner hands over in a directory both can see, one at a time, writing
//!   each one's output and exit code beside it. Nothing else has to reach
//!   into the container, so pm needs no request beyond starting and
//!   stopping it.
//! * one container per service, in the job container's network namespace:
//!   a step reaches `postgres` by name and on `localhost`, as GitHub's own
//!   runners allow. Health checks are passed on and waited for.
//!
//! A container action (`docker://…` or a Dockerfile) is a compose file of its
//! own, `lci-<job>-a<n>.action.yml`, in the job container's network, run
//! once; the plugin removes the image built for it when it is taken down.

use super::beneath::Beneath;
use super::sandbox::{stream, Dirs, Exec, Exit, Inside, Limits, Sandbox};
use anyhow::Context;
use losos_ci_core::runner::agent::Agent;
use losos_ci_core::runner::compose::{ActionRun, Build, JobSpec, Mounts, Names, Project};
use losos_ci_core::runner::podman::Podman;
use losos_ci_core::runner::recipe::Request;
use serde_json::{Map, Value};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// pm and the configuration directory that holds Mesh CI's plugin and the
/// key it is signed with (nix/ci-pm-plugin.nix).
#[derive(Debug, Clone)]
pub struct Tool {
    pub bin: PathBuf,
    pub config: PathBuf,
}

impl Tool {
    /// pm with `config` as its configuration directory.
    pub(crate) fn command(&self, config: &Path) -> Command {
        let mut c = Command::new(&self.bin);
        c.env("XDG_CONFIG_HOME", config)
            .env("RUST_LOG", "warn")
            .stdin(Stdio::null());
        c
    }

    /// `pm container <args>`, answered by Mesh CI's plugin.
    pub(crate) fn container(&self, args: &[&str]) -> Command {
        let mut c = self.command(&self.config);
        c.arg("container").args(args);
        c
    }

    /// What `pm container <args>` printed, or why it failed.
    fn quiet(&self, args: &[&str]) -> anyhow::Result<String> {
        let out = self
            .container(args)
            .output()
            .with_context(|| format!("running pm container {}", args.join(" ")))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!(
                "pm container {}: {}",
                args.first().copied().unwrap_or(""),
                err.trim().lines().last().unwrap_or("failed")
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    /// Take down whatever an earlier runner left behind: every `lci-…`
    /// container there is.
    pub fn sweep(&self) {
        let Ok(names) = self.quiet(&["list"]) else {
            return;
        };
        for name in names
            .lines()
            .map(str::trim)
            .filter(|n| n.starts_with("lci-"))
        {
            let _ = self.quiet(&["remove", name]);
        }
    }
}

pub struct Pm {
    tool: Tool,
    name: String,
    dirs: Dirs,
    /// Its folders, as the Compose documents name them.
    mounts: Mounts,
    /// The agent's directory on the host.
    agent: PathBuf,
    /// The compose files.
    files: PathBuf,
    inside: Inside,
    path: String,
    node: Option<String>,
    limits: Limits,
    steps: u32,
    actions: u32,
    /// A Dockerfile action's image, built when it is run.
    pending: Option<Build>,
}

/// The job a [`Pm`] starts.
#[derive(Clone, Copy)]
pub struct Spec<'a> {
    pub id: &'a str,
    pub containers: JobSpec<'a>,
}

impl Pm {
    /// The job's containers: its own and its services', up and healthy,
    /// with the agent waiting for the first step.
    pub(crate) fn start(
        tool: Tool,
        dirs: &Dirs,
        spec: &Spec<'_>,
        limits: Limits,
        node: Option<String>,
        log: &mut dyn FnMut(&str),
    ) -> anyhow::Result<Pm> {
        let Spec { id, containers } = *spec;
        let name = Names::of_job(id);
        let agent = dirs.root.join("agent");
        let files = dirs.root.join("lci");
        std::fs::create_dir_all(agent.join("steps"))?;
        std::fs::create_dir_all(&files)?;
        // The container's user may not be root, and only this job's
        // directory (0700, the shared user's) leads here.
        set_mode(&agent, 0o777)?;
        set_mode(&agent.join("steps"), 0o777)?;
        std::fs::write(agent.join("agent.sh"), Agent::script())?;
        let mut me = Pm {
            tool,
            name,
            mounts: Self::mounts(dirs, &agent),
            dirs: dirs.clone(),
            agent,
            files,
            inside: Inside::container(),
            path: String::new(),
            node,
            limits,
            steps: 0,
            actions: 0,
            pending: None,
        };
        let compose = Project::literal(me.project().job(&containers, log));
        let file = me.files.join(format!("{}.yml", me.name));
        std::fs::write(&file, serde_json::to_vec_pretty(&compose)?)?;
        let mut up = me.tool.container(&["up"]);
        up.arg(&file);
        let mut quiet = |l: &str| {
            if !Podman::noise(l) {
                log(l);
            }
        };
        match stream(up, Duration::from_mins(30), &|| false, &mut quiet)? {
            Exit::Code(0) => {}
            _ => anyhow::bail!("the job's containers did not start"),
        }
        me.wait_agent()?;
        if let Some(services) = containers.services.as_object() {
            me.wait_healthy(services, log)?;
        }
        me.path = dirs
            .beneath()
            .read_to_string(&me.agent.join("path"))
            .unwrap_or_else(|_| {
                "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin".into()
            });
        Ok(me)
    }

    fn container_name(&self, what: &str) -> String {
        Names::container(&self.name, what)
    }

    fn mounts(dirs: &Dirs, agent: &Path) -> Mounts {
        let host = |path: &Path| path.display().to_string();
        Mounts {
            workspace: host(&dirs.workspace),
            temp: host(&dirs.temp),
            actions: host(&dirs.actions),
            home: host(&dirs.home),
            agent: host(agent),
        }
    }

    fn project(&self) -> Project<'_> {
        Project {
            name: &self.name,
            mounts: &self.mounts,
            inside: &self.inside,
            limits: &self.limits,
            store: self.node.is_some(),
        }
    }

    /// The state the plugin prints: `running`, `exited 1`, `running healthy`.
    fn status(&self, container: &str) -> anyhow::Result<String> {
        Ok(self
            .tool
            .quiet(&["status", container])?
            .lines()
            .last()
            .unwrap_or("")
            .to_string())
    }

    /// The agent says where `$PATH` is once it is up.
    fn wait_agent(&self) -> anyhow::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(120);
        let job = self.container_name("job");
        let mut checked = Instant::now();
        while !self.agent.join("path").exists() {
            if Instant::now() >= deadline {
                anyhow::bail!("the job's container never started its steps");
            }
            if checked.elapsed() >= Duration::from_secs(3) {
                checked = Instant::now();
                let state = self.status(&job).unwrap_or_default();
                if state.starts_with("exited") {
                    anyhow::bail!("the job's container stopped ({state}): its image needs /bin/sh");
                }
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }

    /// GitHub waits for services with a health check to be healthy.
    fn wait_healthy(
        &self,
        services: &Map<String, Value>,
        log: &mut dyn FnMut(&str),
    ) -> anyhow::Result<()> {
        for name in Podman::health_checked(services) {
            let container = Names::service(&self.name, name);
            let deadline = Instant::now() + Duration::from_secs(300);
            log(&format!("Waiting for {name} to be healthy"));
            loop {
                let state = self.status(&container).unwrap_or_default();
                match state.as_str() {
                    _ if Podman::healthy(&state) => break,
                    _ if state.starts_with("exited") => {
                        anyhow::bail!("the service {name} stopped ({state})")
                    }
                    _ if Instant::now() >= deadline => {
                        anyhow::bail!("the service {name} never became healthy ({state})")
                    }
                    _ => std::thread::sleep(Duration::from_secs(2)),
                }
            }
            log(&format!("{name} is healthy"));
        }
        Ok(())
    }

    /// Hand a step to the agent and follow its log until it ends.
    fn agent_step(
        &mut self,
        e: &Exec<'_>,
        stop: &dyn Fn() -> bool,
        out: &mut dyn FnMut(&str),
    ) -> anyhow::Result<Exit> {
        self.steps += 1;
        let dir = self.agent.join("steps").join(self.steps.to_string());
        let jail = self.dirs.beneath();
        jail.create_dir_all(&dir)?;
        jail.set_mode(&dir, 0o777)?;
        jail.write(&dir.join("run.sh"), Agent::step(e).as_bytes())?;
        jail.write(&dir.join("ready"), b"")?;

        let deadline = Instant::now() + e.timeout;
        let job = self.container_name("job");
        let mut tail = Tail::new(jail.clone(), dir.join("log"));
        let mut ended: Option<(Exit, Instant)> = None;
        let mut checked = Instant::now();
        loop {
            tail.read(out);
            if let Ok(code) = jail.read_to_string(&dir.join("code")) {
                tail.read(out);
                tail.flush(out);
                return Ok(match ended {
                    Some((why, _)) => why,
                    None => Exit::Code(code.trim().parse().unwrap_or(-1)),
                });
            }
            match ended {
                None => {
                    let why = if stop() {
                        Some(Exit::Stopped)
                    } else if Instant::now() >= deadline {
                        Some(Exit::TimedOut)
                    } else {
                        None
                    };
                    if let Some(why) = why {
                        jail.write(&dir.join("cancel"), b"")?;
                        ended = Some((why, Instant::now()));
                    }
                }
                Some((why, since)) if since.elapsed() > Duration::from_secs(20) => {
                    tail.flush(out);
                    return Ok(why);
                }
                Some(_) => {}
            }
            if checked.elapsed() >= Duration::from_secs(5) {
                checked = Instant::now();
                let state = self.status(&job).unwrap_or_default();
                if !state.is_empty() && !state.starts_with("running") {
                    tail.flush(out);
                    anyhow::bail!("the job's container stopped ({state})");
                }
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

/// A log file read as it grows, never through a link the job planted.
struct Tail {
    jail: Beneath,
    path: PathBuf,
    at: u64,
    partial: String,
}

impl Tail {
    fn new(jail: Beneath, path: PathBuf) -> Tail {
        Tail {
            jail,
            path,
            at: 0,
            partial: String::new(),
        }
    }

    fn read(&mut self, out: &mut dyn FnMut(&str)) {
        let Ok(mut f) = self.jail.file(&self.path) else {
            return;
        };
        if f.seek(SeekFrom::Start(self.at)).is_err() {
            return;
        }
        let mut buf = Vec::new();
        if f.read_to_end(&mut buf).is_err() {
            return;
        }
        self.at += buf.len() as u64;
        self.partial.push_str(&String::from_utf8_lossy(&buf));
        while let Some(i) = self.partial.find('\n') {
            let line: String = self.partial.drain(..=i).collect();
            out(line.trim_end_matches(['\n', '\r']));
        }
    }

    fn flush(&mut self, out: &mut dyn FnMut(&str)) {
        if !self.partial.is_empty() {
            out(&std::mem::take(&mut self.partial));
        }
    }

    /// The text of a k8s-file log since the last call, as lines.
    fn read_k8s(&mut self, partial: &mut String, out: &mut dyn FnMut(&str)) {
        let mut raw = Vec::new();
        self.read(&mut |l| raw.push(l.to_string()));
        Podman::k8s_lines(&raw.join("\n"), partial, out);
    }
}

fn set_mode(p: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode))
}

impl Sandbox for Pm {
    fn inside(&self) -> &Inside {
        &self.inside
    }

    fn base_path(&self) -> String {
        self.path.clone()
    }

    fn node(&self) -> Option<String> {
        self.node.clone()
    }

    fn exec(
        &mut self,
        e: &Exec<'_>,
        stop: &dyn Fn() -> bool,
        out: &mut dyn FnMut(&str),
    ) -> anyhow::Result<Exit> {
        self.agent_step(e, stop, out)
    }

    fn run_image(
        &mut self,
        image: &str,
        entrypoint: Option<&str>,
        e: &Exec<'_>,
        stop: &dyn Fn() -> bool,
        out: &mut dyn FnMut(&str),
    ) -> anyhow::Result<Exit> {
        self.actions += 1;
        let n = self.actions;
        let container = self.container_name(&format!("a{n}"));
        let log_file = self.files.join(format!("a{n}.log"));
        let build = self.pending.take();
        let run = ActionRun {
            container: &container,
            image,
            entrypoint,
            build: build.as_ref(),
            log_file: &log_file.to_string_lossy(),
        };
        let compose = Project::literal(self.project().action(&run, e));
        let file = self.files.join(format!("{container}.action.yml"));
        std::fs::write(&file, serde_json::to_vec_pretty(&compose)?)?;

        let mut up = self.tool.container(&["up"]);
        up.arg(&file);
        let mut quiet = |l: &str| {
            if !Podman::noise(l) {
                out(l);
            }
        };
        let started = stream(up, Duration::from_mins(30), stop, &mut quiet)?;
        let result = (|| -> anyhow::Result<Exit> {
            match started {
                Exit::Code(0) => {}
                Exit::Code(_) => anyhow::bail!("the action's container did not start"),
                other => return Ok(other),
            }
            let deadline = Instant::now() + e.timeout;
            let mut tail = Tail::new(self.dirs.beneath(), log_file.clone());
            let mut partial = String::new();
            let mut ended: Option<Exit> = None;
            loop {
                tail.read_k8s(&mut partial, out);
                let state = self.status(&container).unwrap_or_default();
                if let Some(code) = Podman::exit_code(&state) {
                    tail.read_k8s(&mut partial, out);
                    if !partial.is_empty() {
                        out(&partial);
                    }
                    return Ok(ended.unwrap_or(Exit::Code(code)));
                }
                if ended.is_none() {
                    let why = if stop() {
                        Some(Exit::Stopped)
                    } else if Instant::now() >= deadline {
                        Some(Exit::TimedOut)
                    } else {
                        None
                    };
                    if let Some(why) = why {
                        ended = Some(why);
                        let _ = self.tool.quiet(&["stop", &container]);
                    }
                } else if state.is_empty() {
                    return Ok(ended.unwrap_or(Exit::Stopped));
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        })();
        let mut down = self.tool.container(&["down"]);
        down.arg(&file);
        let _ = down.stdout(Stdio::null()).stderr(Stdio::null()).status();
        result
    }

    fn build_image(
        &mut self,
        context: &Path,
        dockerfile: &str,
        out: &mut dyn FnMut(&str),
    ) -> anyhow::Result<String> {
        // Built by the compose file that runs it, so the image never
        // outlives the step.
        let tag = format!(
            "localhost/{}",
            self.container_name(&format!("a{}", self.actions + 1))
        );
        out(&format!("Building {tag} from {dockerfile}"));
        self.pending = Some(Build {
            tag: tag.clone(),
            context: context.display().to_string(),
            dockerfile: dockerfile.to_string(),
        });
        Ok(tag)
    }

    fn finish(&mut self) {
        let _ = self.dirs.beneath().write(&self.agent.join("done"), b"");
        let mut down = self.tool.container(&["down"]);
        down.arg(self.files.join(format!("{}.yml", self.name)));
        let _ = down.stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

/// `uses: losos-project/pm@<ref>`: build or explain a pm recipe from the
/// workspace, on the host as the shared user, in pm's own jail. The recipe
/// must be signed by one of the keys the step trusts.
pub struct Recipe<'a> {
    pub tool: &'a Tool,
    pub dirs: &'a Dirs,
    pub request: &'a Request,
}

impl Recipe<'_> {
    /// Run it; the exit and the archives it made, relative to the workspace.
    pub(crate) fn run(
        &self,
        timeout: Duration,
        stop: &dyn Fn() -> bool,
        out: &mut dyn FnMut(&str),
    ) -> anyhow::Result<(Exit, Vec<String>)> {
        self.request.check().map_err(anyhow::Error::msg)?;
        let config = self.dirs.root.join("pm-config");
        let trusted = config.join("pm").join("trusted");
        std::fs::create_dir_all(&trusted)?;
        for key in &self.request.trust {
            let key = Request::public_key(key).map_err(anyhow::Error::msg)?;
            std::fs::write(trusted.join(format!("{key}.pub")), format!("{key}\n"))?;
        }
        let before = archives(&self.dirs.workspace);
        let mut cmd = self.tool.command(&config);
        cmd.arg("--no-plugins")
            .arg(&self.request.command)
            .arg(&self.request.recipe);
        if self.request.permissive {
            cmd.arg("--permissive");
        }
        cmd.current_dir(&self.dirs.workspace)
            .env("RUST_LOG", "info")
            .env("HOME", &self.dirs.home)
            .env("TMPDIR", &self.dirs.temp)
            .env("NO_COLOR", "1");
        let exit = stream(cmd, timeout, stop, out)?;
        let made = archives(&self.dirs.workspace)
            .into_iter()
            .filter(|a| !before.contains(a))
            .collect();
        Ok((exit, made))
    }
}

/// Every `.cpkg` under `dir`, relative to it.
fn archives(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|x| x == "cpkg") {
                if let Ok(rel) = p.strip_prefix(dir) {
                    found.push(rel.to_string_lossy().into_owned());
                }
            }
        }
    }
    found.sort();
    found
}

#[cfg(test)]
mod tests;
