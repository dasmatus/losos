//! The app's icon in the tray, there for as long as the app runs, and the
//! app without its window: while syncing is on it stays, and closing the
//! window frees the web view alone, unless the person chose otherwise.

mod press;
mod report;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Manager, RunEvent};

use crate::desk::Desk;
use crate::guard::Guard;
use crate::login::Login;
use crate::setup::Setup;
use crate::stays::Stays;
use crate::sync::{Every, Kept, Sync};
use crate::tray::Tray;
pub(crate) use report::{Choice, Report, Row};

#[derive(Default)]
struct Now {
    every: Every,
    /// What the tray was last told, once it was.
    report: Option<Report>,
    tray: Option<Tray>,
    login: Option<bool>,
    /// The boxes whose syncing was begun.
    begun: BTreeSet<String>,
}

pub(crate) struct Resident {
    stays: Stays,
    /// Never waited for on the main thread, which the tray may wait for.
    now: Mutex<Now>,
    syncing: AtomicBool,
    quitting: AtomicBool,
    /// Whether the desktop shows the icon; one without a tray does not.
    seen: AtomicBool,
    opening: Mutex<()>,
}

impl Resident {
    pub(crate) fn new(own: &Path) -> Resident {
        Resident {
            stays: Stays::within(own),
            now: Mutex::default(),
            syncing: AtomicBool::new(false),
            quitting: AtomicBool::new(false),
            seen: AtomicBool::new(false),
            opening: Mutex::default(),
        }
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn stays(&self) -> bool {
        self.stays.on()
    }

    /// Bring everything in line with what is synced now: the syncing itself,
    /// the icon, and the start with the person's session. Without a window
    /// or anything to stay for, the app ends.
    pub(crate) fn refresh(app: &AppHandle) {
        let resident = app.state::<Resident>();
        if resident.quitting.load(Ordering::Relaxed) {
            return;
        }
        let stays = resident.stays();
        let mut now = resident.now();
        let kept = now.every.wanted(app);
        resident.syncing.store(!kept.is_empty(), Ordering::Relaxed);
        Resident::begin(app, &mut now, &kept, stays);
        let report = Report::of(kept.iter().map(Kept::syncing), stays);
        if now.report.as_ref() != Some(&report) {
            Tray::show(app, &mut now.tray, &report);
            Login::says(&report);
            now.report = Some(report);
        }
        let login = stays && !kept.is_empty();
        let before = now.login.replace(login);
        if before != Some(login) {
            Login::settle(app, login, before.is_none());
        }
        drop(now);
        let opening = resident.opening.try_lock().is_err();
        if !login && !opening && app.get_webview_window("main").is_none() {
            app.exit(0);
        }
    }

    /// Begin syncing with the boxes it was just turned on for.
    fn begin(app: &AppHandle, now: &mut Now, kept: &[Kept], stays: bool) {
        let urls: BTreeSet<String> = kept.iter().map(|one| one.syncing().url().clone()).collect();
        for one in kept {
            if !now.begun.contains(one.syncing().url()) {
                Sync::begin(app, one, stays);
            }
        }
        now.begun = urls;
    }

    /// The tray says whether there is a place for the icon.
    pub(crate) fn seen(app: &AppHandle, there: bool) {
        app.state::<Resident>().seen.store(there, Ordering::Relaxed);
    }

    /// What the app hears from the system.
    pub(crate) fn heard(app: &AppHandle, event: &RunEvent) {
        // The first events come before the app is set up.
        let Some(resident) = app.try_state::<Resident>() else {
            return;
        };
        match event {
            RunEvent::ExitRequested {
                code: None, api, ..
            } if resident.remains() => {
                api.prevent_exit();
                app.state::<Desk>().begin(None);
                #[cfg(target_os = "macos")]
                let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
            RunEvent::Exit if resident.quitting.load(Ordering::Relaxed) || !resident.stays() => {
                Sync::end(app);
            }
            #[cfg(target_os = "macos")]
            RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } => Resident::open(app),
            _ => {}
        }
    }

    /// Whether the app goes on without a window. Where `losos` does the
    /// syncing and the desktop has no tray, there is nothing to stay for.
    fn remains(&self) -> bool {
        let seen = !Setup::published() || self.seen.load(Ordering::Relaxed);
        self.syncing.load(Ordering::Relaxed) && self.stays() && seen
    }

    /// Show the window, made anew when it was closed.
    pub(crate) fn open(app: &AppHandle) {
        let app = app.clone();
        // Windows cannot make a window on the thread that hears its events.
        std::thread::spawn(move || {
            let resident = app.state::<Resident>();
            let _one = resident.opening.lock();
            #[cfg(target_os = "macos")]
            let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
            let window = app.get_webview_window("main").map_or_else(
                || Guard::window(&app).map_err(|error| error.to_string()),
                Ok,
            );
            match window {
                Ok(window) => {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                Err(error) => eprintln!("losos: {error}"),
            }
        });
    }

    /// Syncing with the box at `url` ended, so it can begin again.
    pub(crate) fn ended(app: &AppHandle, url: &str) {
        app.state::<Resident>().now().begun.remove(url);
    }

    /// Every box syncing is on for.
    pub(crate) fn kept(app: &AppHandle) -> Vec<Kept> {
        app.state::<Resident>().now().every.wanted(app)
    }
}
