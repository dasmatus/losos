//! The git repository a store mirrors, and the git commands run on it.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::error::{Area, Fail, Result};

use super::head::Head;
use super::sha::GitSha;

/// Variables a git hook runs with that must not reach our commands.
#[derive(Clone, Copy)]
enum HookVar {
    Dir,
    WorkTree,
    IndexFile,
    ObjectDirectory,
    Alternates,
    Quarantine,
    Namespace,
    CommonDir,
    ConfigCount,
    ConfigParameters,
}

impl HookVar {
    fn all() -> [HookVar; 10] {
        use HookVar::{
            Alternates, CommonDir, ConfigCount, ConfigParameters, Dir, IndexFile, Namespace,
            ObjectDirectory, Quarantine, WorkTree,
        };
        [
            Dir,
            WorkTree,
            IndexFile,
            ObjectDirectory,
            Alternates,
            Quarantine,
            Namespace,
            CommonDir,
            ConfigCount,
            ConfigParameters,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            HookVar::Dir => "GIT_DIR",
            HookVar::WorkTree => "GIT_WORK_TREE",
            HookVar::IndexFile => "GIT_INDEX_FILE",
            HookVar::ObjectDirectory => "GIT_OBJECT_DIRECTORY",
            HookVar::Alternates => "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            HookVar::Quarantine => "GIT_QUARANTINE_PATH",
            HookVar::Namespace => "GIT_NAMESPACE",
            HookVar::CommonDir => "GIT_COMMON_DIR",
            HookVar::ConfigCount => "GIT_CONFIG_COUNT",
            HookVar::ConfigParameters => "GIT_CONFIG_PARAMETERS",
        }
    }
}

/// What git's HEAD holds.
pub(super) enum GitHead {
    Branch(String),
    Detached(GitSha),
}

/// A bare git repository on disk.
#[derive(losos_fields::Fields)]
#[fields(names(value), get, edit, new)]
pub(super) struct GitDir<'a>(&'a Path);

impl GitDir<'_> {
    /// git with this repository, no hooks, and none of a calling
    /// hook's environment (`GIT_DIR`, a push's quarantine).
    pub(super) fn command(&self) -> Command {
        let mut cmd = Command::new("git");
        for var in HookVar::all() {
            cmd.env_remove(var.name());
        }
        cmd.args(["-c", "core.hooksPath=/dev/null", "--git-dir"])
            .arg(self.0);
        cmd
    }

    pub(super) fn missing(e: &std::io::Error) -> Fail {
        Area::Mirror
            .fail(format!("could not run git: {e}"))
            .help("git must be on PATH")
    }

    /// A failed command as a failure that quotes git's own words.
    pub(super) fn refused(what: &str, out: &Output) -> Fail {
        Area::Mirror
            .fail(format!("git {what} refused the export"))
            .help(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }

    pub(super) fn exists(&self) -> bool {
        self.0.join("objects").is_dir()
    }

    /// Standard output of a command that succeeded, else `None`.
    fn text(&self, args: &[&str]) -> Result<Option<String>> {
        let out = self
            .command()
            .args(args)
            .output()
            .map_err(|e| Self::missing(&e))?;
        Ok(out
            .status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned()))
    }

    /// Every ref and the SHA-1 it holds; `None` for no repository.
    pub(super) fn refs(&self) -> Result<Option<Vec<(String, GitSha)>>> {
        let Some(listed) = self.text(&["for-each-ref", "--format=%(objectname) %(refname)"])?
        else {
            return Ok(None);
        };
        let mut out = Vec::new();
        for line in listed.lines() {
            if let Some((sha, name)) = line.split_once(' ') {
                out.push((name.to_string(), GitSha::parse(sha)?));
            }
        }
        Ok(Some(out))
    }

    /// The branch HEAD names, or where a detached HEAD points.
    pub(super) fn head(&self) -> Result<Option<GitHead>> {
        if let Some(name) = self.text(&["symbolic-ref", "-q", "HEAD"])? {
            let name = name.trim();
            if !name.is_empty() {
                return Ok(Some(GitHead::Branch(name.to_string())));
            }
        }
        match self.text(&["rev-parse", "-q", "--verify", "HEAD"])? {
            Some(sha) => Ok(Some(GitHead::Detached(GitSha::parse(sha.trim())?))),
            None => Ok(None),
        }
    }

    pub(super) fn init_bare(&self) -> Result<()> {
        std::fs::create_dir_all(self.0)?;
        let out = Command::new("git")
            .args(["init", "--bare", "-q"])
            .arg(self.0)
            .output()
            .map_err(|e| Self::missing(&e))?;
        if !out.status.success() {
            return Err(Self::refused("init --bare", &out));
        }
        Ok(())
    }

    /// Run `update-ref --stdin` over `script`, all or nothing.
    pub(super) fn update_refs(&self, script: &str) -> Result<()> {
        let mut child = self
            .command()
            .args(["update-ref", "--stdin"])
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Self::missing(&e))?;
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(script.as_bytes())?;
        let out = child.wait_with_output()?;
        if !out.status.success() {
            return Err(Self::refused("update-ref", &out));
        }
        Ok(())
    }

    /// Point HEAD at a branch, or detach it at `sha`.
    pub(super) fn point_head(&self, head: &Head, sha: Option<GitSha>) -> Result<()> {
        let mut cmd = self.command();
        match (head, sha) {
            (Head::Branch(name), _) => cmd.args(["symbolic-ref", "HEAD", name]),
            (Head::Detached(_), Some(sha)) => {
                cmd.args(["update-ref", "--no-deref", "HEAD", sha.hex().as_str()])
            }
            (Head::Detached(_), None) => return Ok(()),
        };
        cmd.output().map_err(|e| Self::missing(&e))?;
        Ok(())
    }
}
