//! Asking tools for their versions, which are part of every key.

use crate::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use speedrun_core::check::CheckJob;

pub(crate) trait ProgramProbe {
    /// Run a probe command (`--version` / `rustc -vV`) capped at
    /// 64 KiB of output and a 2 s deadline: a hanging or spewing tool
    /// must not hang or OOM the whole check before any job runs.
    fn probe_output<S: AsRef<std::ffi::OsStr>>(&self, args: &[S], cwd: &Path) -> String;

    fn on_path(&self) -> bool;
}

impl ProgramProbe for str {
    fn probe_output<S: AsRef<std::ffi::OsStr>>(&self, args: &[S], cwd: &Path) -> String {
        let Ok(mut child) = Command::new(self)
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return String::new();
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
                Ok(Some(_)) | Err(_) => break,
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
        let bytes = reader.join().unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn on_path(&self) -> bool {
        let Some(path) = std::env::var_os("PATH") else {
            return false;
        };
        std::env::split_paths(&path).any(|d| d.join(self).is_file())
    }
}

pub(crate) trait ToolVersions {
    /// Each keyed tool's `--version`, probed in parallel with a time limit, so
    /// an upgraded toolchain never replays an old green. Cargo's entry carries
    /// `rustc -vV` and is also returned alone as the toolchain id ("" without
    /// cargo).
    fn probe_versions(&self, planned: &[CheckJob]) -> (BTreeMap<String, String>, String);
}

impl ToolVersions for std::path::Path {
    fn probe_versions(&self, planned: &[CheckJob]) -> (BTreeMap<String, String>, String) {
        let mut needed: BTreeSet<String> = planned
            .iter()
            .filter(|j| j.cacheable())
            .map(|j| j.program().clone())
            .collect();
        let any_cargo = planned.iter().any(|j| *j.program() == "cargo");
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
                    let out = prog.probe_output(&[arg], self);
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
        let mut versions = bag
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let rustc_vv = versions.remove("rustc").unwrap_or_default();
        if !any_cargo {
            return (versions, String::new());
        }
        let cargo = versions.get("cargo").map_or("", String::as_str);
        let rustc_id = format!("{cargo}|{rustc_vv}");
        versions.insert("cargo".to_string(), rustc_id.clone());
        (versions, rustc_id)
    }
}
