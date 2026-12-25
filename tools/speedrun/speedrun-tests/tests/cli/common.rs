//! Running the binary in throwaway folders, and the small file and
//! git helpers every case uses.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

/// Every case spawns processes; on a slow runner the default 30 s
/// for a property's whole search is too little.
/// How long a property may run.
pub(crate) enum Budget {}

impl Budget {
    pub(crate) fn millis() -> u64 {
        10 * 60 * 1000
    }
}

/// The binary under test: `SPEEDRUN_BIN`, else a debug build of
/// `../speedrun`, made once per test process in a target directory of its
/// own, so it never waits on the lock of the build running these tests.
pub(crate) fn bin() -> &'static Path {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        if let Some(path) = std::env::var_os("SPEEDRUN_BIN") {
            return PathBuf::from(path);
        }
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../speedrun");
        let target =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/speedrun-under-test");
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let out = Command::new(cargo)
            .args(["build", "--quiet", "--manifest-path"])
            .arg(crate_dir.join("Cargo.toml"))
            .arg("--target-dir")
            .arg(&target)
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .expect("run cargo build for speedrun");
        assert!(
            out.status.success(),
            "building speedrun failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        target.join("debug/speedrun")
    })
}

#[derive(losos_fields::Fields)]
#[fields(names(value), get, edit)]
pub(crate) struct TempDir(PathBuf);

impl TempDir {
    pub(crate) fn new(tag: &str) -> TempDir {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "speedrun-test-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn run_env(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir)
        .env("SPEEDRUN_TIME", "1700000000")
        .env_remove("RUST_LOG");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.args(args).output().unwrap()
}

pub(crate) fn run(dir: &Path, args: &[&str]) -> Output {
    run_env(dir, args, &[])
}

pub(crate) fn ok(dir: &Path, args: &[&str]) -> String {
    let out = run(dir, args);
    assert!(
        out.status.success(),
        "speedrun {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub(crate) fn write(path: &Path, text: impl AsRef<[u8]>) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}

pub(crate) fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("read failed: {e}"))
}

pub(crate) fn s(path: &Path) -> &str {
    path.to_str().unwrap()
}

pub(crate) fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33).to_le_bytes()[0]
        })
        .collect()
}

pub(crate) fn count_objects(stdout: &str) -> usize {
    // "pushed main 17 object(s), ..."
    stdout
        .split_whitespace()
        .find_map(|tok| tok.parse().ok())
        .unwrap_or_else(|| panic!("no object count in: {stdout}"))
}

pub(crate) fn lines(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("l{i}")).collect()
}

pub(crate) fn text(lines: &[String]) -> String {
    lines.iter().fold(String::new(), |mut out, l| {
        let _ = writeln!(out, "{l}");
        out
    })
}

pub(crate) fn git(args: &[&str], dir: &Path) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "Tester")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "Tester")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub(crate) fn git_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    git(&["init", "-q", "--initial-branch=main"], dir);
    git(&["config", "user.email", "t@example.com"], dir);
    git(&["config", "user.name", "Tester"], dir);
}
