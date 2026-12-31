//! Syncing on a desktop. A published `losos` does it as a service of the
//! person's session; elsewhere, and in a Flatpak, this app does for as long
//! as it runs, which is until it is quit (`resident`).

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use losos::app::Syncing;
use losos::sync::{Background, Stage, Status};
use serde_json::Value;
use tauri::{AppHandle, Manager, WebviewWindow};

use super::{Every, Kept, Sync};
use crate::resident::Resident;
use crate::setup::Setup;
use crate::Failure;

impl Sync {
    /// Begin syncing with a box, once for as long as it is on for it.
    pub(crate) fn begin(app: &AppHandle, kept: &Kept, stays: bool) {
        let paused = kept.syncing().folder().paused();
        if !Setup::published() {
            Sync::older(kept);
            let (app, syncing) = (app.clone(), kept.syncing().clone());
            std::thread::spawn(move || {
                Sync::until_off(&syncing);
                Resident::ended(&app, syncing.url());
            });
            return;
        }
        let Some(service) = kept.service() else {
            return;
        };
        let begun = if paused {
            service.stop()
        } else {
            service.start()
        };
        // Whoever turned syncing on had it start with every session.
        let settled = if stays {
            Ok(())
        } else {
            service.with_sessions(false)
        };
        Sync::note(begun.and(settled));
    }

    /// Before its tray the app was started once more for every box, which
    /// may be how this one was.
    fn older(kept: &Kept) {
        let Some(service) = kept.service() else {
            return;
        };
        if std::env::args().any(|word| word == "--sync") {
            service.forget();
        } else {
            Sync::note(service.off());
        }
    }

    /// Sync until the person turns it off, trying again after a stop.
    fn until_off(syncing: &Syncing) {
        let folder = syncing.folder();
        while folder.wanted() {
            let Err(problem) = syncing.watch(|| true, |_| {}) else {
                return;
            };
            // Another program at the same folder says itself how it is doing.
            if problem.code() != "losos::sync::running" {
                let status = Status::default()
                    .with_stage(Stage::Failed)
                    .with_folder(folder.at().display().to_string())
                    .with_detail(Some(problem.message().clone()));
                let _ = status.save(folder.state());
                eprintln!("losos: {}", problem.message());
            }
            for _ in 0..30 {
                if folder.wanted() {
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        }
    }

    fn note(done: losos::problem::Result<()>) {
        if let Err(problem) = done {
            eprintln!("losos: {}", problem.message());
        }
    }

    pub(super) fn background(url: &str) -> losos::problem::Result<Background> {
        let program = std::env::current_exe().unwrap_or_default();
        Background::new(url, &program, &["--sync", url], &std::env::vars().collect())
    }

    /// Stop what syncs without the app, until the app is opened again or the
    /// person signs in to the computer. The app's own threads end with it.
    pub(crate) fn end(app: &AppHandle) {
        if Setup::published() {
            for service in Every::default()
                .wanted(app)
                .iter()
                .filter_map(Kept::service)
            {
                Sync::note(service.stop());
            }
        }
    }

    /// Whether what syncs without the app starts with the person's session.
    pub(crate) fn with_sessions(app: &AppHandle, on: bool) {
        for service in Resident::kept(app).iter().filter_map(Kept::service) {
            Sync::note(service.with_sessions(on));
        }
    }

    /// Pause syncing with every box, or go on. A `losos` from before there
    /// was a pause heeds only being stopped.
    pub(crate) fn pause_all(app: &AppHandle, on: bool) {
        for kept in Resident::kept(app) {
            Sync::note(kept.syncing().folder().pause(on));
            if let Some(service) = kept.service().filter(|_| Setup::published()) {
                Sync::note(if on { service.stop() } else { service.start() });
            }
        }
    }

    /// The refresh that every change is followed by begins it.
    pub(super) fn keep_going(window: &WebviewWindow, _syncing: &Syncing) {
        Resident::refresh(window.app_handle());
    }

    /// Its thread stops by itself once the folder is not wanted.
    pub(super) fn rest(window: &WebviewWindow, _syncing: &Syncing) {
        Resident::refresh(window.app_handle());
    }

    /// What the page is told, with whether syncing outlives the window.
    pub(super) fn and_stays(window: &WebviewWindow, mut said: Value) -> Value {
        said["stays"] = window.state::<Resident>().stays().into();
        said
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
        Sync::shown(at)
    }

    /// Show the folder synced with the box at `url`.
    pub(crate) fn reveal(app: &AppHandle, url: &str) {
        let found = Sync::with(app, url).map_err(Failure::from);
        if let Err(refused) = found.and_then(|own| Sync::shown(own.folder().at())) {
            eprintln!("losos: {refused:?}");
        }
    }

    fn shown(at: &Path) -> Result<(), Failure> {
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
