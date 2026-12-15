//! A scratch directory, and git and speedrun run inside it with fixed
//! names, times and no outside configuration.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A directory removed when the test ends.
pub struct Sandbox(pub PathBuf);

/// git run in a directory.
pub struct Git<'a>(pub &'a Path);

/// The speedrun binary under test, run in a directory.
pub struct Speedrun<'a>(pub &'a Path);

impl Sandbox {
    pub fn new(tag: &str) -> Sandbox {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let name = format!("speedrun-mirror-{tag}-{}-{n}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        Sandbox(path)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Git<'_> {
    pub fn run(&self, args: &[&str]) -> String {
        self.feed(args, &[])
    }

    /// Run with `input` on stdin; the test fails if git does.
    pub fn feed(&self, args: &[&str], input: &[u8]) -> String {
        let mut child = Command::new("git")
            .current_dir(self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "Ana")
            .env("GIT_AUTHOR_EMAIL", "ana@example.org")
            .env("GIT_COMMITTER_NAME", "Ben")
            .env("GIT_COMMITTER_EMAIL", "ben@example.org")
            .env("GIT_AUTHOR_DATE", "1700000000 +0200")
            .env("GIT_COMMITTER_DATE", "1700000500 -0500")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let out = child.wait_with_output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "git {args:?}: {err}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Every ref with its SHA-1 and type, as git lists them.
    pub fn refs(&self) -> String {
        self.run(&[
            "for-each-ref",
            "--format=%(objectname) %(objecttype) %(refname)",
        ])
    }
}

impl Speedrun<'_> {
    pub fn run(&self, args: &[&str], input: &[u8]) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_speedrun"))
            .current_dir(self.0)
            .env("SPEEDRUN_TIME", "1700000000")
            .env("SPEEDRUN_AUTHOR", "Cy <cy@example.org>")
            .env_remove("RUST_LOG")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    }

    /// Run with no input; the test fails if speedrun does.
    pub fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args, b"");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "speedrun {args:?}: {err}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }
}
