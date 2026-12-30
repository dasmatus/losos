//! Syncing on a desktop without a `losos`: the app started a second time,
//! without a window, by the person's session. A Flatpak cannot ask the
//! session for that, so there the open app syncs.

use std::path::Path;
use std::process::Command;

use losos::app::Syncing;
use losos::keychain::own::Own;
use losos::sync::{Background, Folder};
use tauri::WebviewWindow;

use super::Sync;
use crate::sandbox::Sandbox;
use crate::Failure;

impl Sync {
    pub(super) fn keep_going(_window: &WebviewWindow, syncing: &Syncing) {
        if Sandbox::here() {
            let own = syncing.clone();
            std::thread::spawn(move || Sync::until_off(&own));
            return;
        }
        if let Err(problem) = Sync::background(syncing.url()).and_then(|own| own.on()) {
            eprintln!("losos: {}", problem.message());
        }
    }

    fn until_off(syncing: &Syncing) {
        if let Err(problem) = syncing.watch(|| true, |_| {}) {
            eprintln!("losos: {}", problem.message());
        }
    }

    pub(super) fn rest(_window: &WebviewWindow, syncing: &Syncing) -> Result<(), Failure> {
        // Its thread stops by itself once the folder is not wanted.
        if Sandbox::here() {
            return Ok(());
        }
        Ok(Sync::background(syncing.url())?.off()?)
    }

    fn background(url: &str) -> losos::problem::Result<Background> {
        let program = std::env::current_exe().unwrap_or_default();
        Background::new(url, &program, &["--sync", url], &std::env::vars().collect())
    }

    pub(super) fn device(_window: &WebviewWindow) -> String {
        let named = std::env::var("COMPUTERNAME").ok();
        let kernel = || std::fs::read_to_string("/proc/sys/kernel/hostname").ok();
        named.or_else(kernel).unwrap_or_else(|| {
            let asked = Command::new("hostname").output();
            asked.map_or_else(
                |_| std::env::consts::OS.to_string(),
                |answer| String::from_utf8_lossy(&answer.stdout).into_owned(),
            )
        })
    }

    pub(super) fn show(_window: &WebviewWindow, at: &Path) -> Result<(), Failure> {
        let program = match std::env::consts::OS {
            "windows" => "explorer",
            "macos" => "open",
            _ => "xdg-open",
        };
        let mut command = Command::new(program);
        losos::app::Program::own_environment(&mut command);
        let mut child = command
            .arg(at)
            .spawn()
            .map_err(|error| Failure::new("losos::app::folder", error.to_string()))?;
        std::thread::spawn(move || child.wait());
        Ok(())
    }
}

/// The app started without a window.
pub struct Alone;

impl Alone {
    /// Sync with the box at `url` until the person turns it off.
    pub fn run(url: &str) {
        let env = std::env::vars().collect();
        let done = Folder::of(url, &env, None).and_then(|folder| {
            let syncing = Syncing::build()
                .url(url.to_string())
                .folder(folder)
                .keychain(Own::keychain(Path::new("")))
                .done();
            syncing.watch(|| true, |_| {})
        });
        if let Err(problem) = done {
            eprintln!("losos: {}", problem.message());
        }
    }
}
