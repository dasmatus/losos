//! Asking tools for their versions, which are part of every key.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use speedrun_core::check::CheckJob;

use super::relevant::cacheable;

/// Run a probe command (`--version` / `rustc -vV`) capped at
/// 64 KiB of output and a 2 s deadline: a hanging or spewing tool
/// must not hang or OOM the whole check before any job runs.
fn probe_output<S: AsRef<std::ffi::OsStr>>(program: &str, args: &[S], cwd: &Path) -> String {
    let mut child = match Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return String::new(),
    };
    let mut pipe = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = pipe.take() {
            let _ = p.take(65_536).read_to_end(&mut buf);
        }
        buf
    });
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => break,
        }
    }
    let bytes = reader.join().unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

pub(crate) fn on_path(program: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|d| d.join(program).is_file())
}

/// Each keyed tool's `--version`, probed in parallel. Tool versions
/// are part of every key: a toolchain upgrade must not replay
/// yesterday's green. Probe only programs that feed a key
/// (cacheable jobs, plus cargo/rustc for target-dir namespacing and
/// cargo keys), each time-boxed: sequential unbounded probes cost
/// ~100ms+ on real tools and hang forever on a stuck one. Cargo's
/// entry carries the full `rustc -vV` too, and is also returned on
/// its own as the toolchain id ("" without cargo).
pub(crate) fn probe_versions(
    root: &Path,
    planned: &[CheckJob],
) -> (BTreeMap<String, String>, String) {
    let mut needed: BTreeSet<String> = planned
        .iter()
        .filter(|j| cacheable(j))
        .map(|j| j.program.clone())
        .collect();
    let any_cargo = planned.iter().any(|j| j.program == "cargo");
    if any_cargo {
        needed.insert("cargo".to_string());
    }
    let mut tasks: Vec<(String, &str)> = needed.into_iter().map(|p| (p, "--version")).collect();
    if any_cargo {
        tasks.push(("rustc".to_string(), "-vV"));
    }
    let bag: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for (prog, arg) in tasks {
            let bag = &bag;
            s.spawn(move || {
                let out = probe_output(&prog, &[arg], root);
                let val = if prog == "rustc" {
                    out
                } else {
                    out.lines().next().unwrap_or("").trim().to_string()
                };
                if let Ok(mut b) = bag.lock() {
                    b.insert(prog, val);
                }
            });
        }
    });
    let mut versions = bag.into_inner().unwrap_or_else(|e| e.into_inner());
    let rustc_vv = versions.remove("rustc").unwrap_or_default();
    if !any_cargo {
        return (versions, String::new());
    }
    let cargo = versions.get("cargo").map(String::as_str).unwrap_or("");
    let rustc_id = format!("{cargo}|{rustc_vv}");
    versions.insert("cargo".to_string(), rustc_id.clone());
    (versions, rustc_id)
}
