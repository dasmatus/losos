//! Every box syncing is on for, whichever of them is open. Reading a
//! folder's record is work for a large one, so the folders are found once
//! and again when the boxes the app knows change.

use std::path::PathBuf;
use std::time::SystemTime;

use losos::app::Syncing;
use losos::sync::Background;
use tauri::{AppHandle, Manager};

use super::Sync;
use crate::sandbox::Sandbox;
use crate::setup::Setup;
use crate::{saved, Shared};

/// Syncing with one box, and the program that does it where the app does not.
#[derive(Clone, losos_fields::Fields)]
#[fields(get(syncing))]
pub(crate) struct Kept {
    syncing: Syncing,
    background: Option<Background>,
}

impl Kept {
    /// The program of the person's session that syncs with it.
    pub(super) fn service(&self) -> Option<&Background> {
        self.background.as_ref()
    }

    /// Whether the person turned it on. A `losos sync` run by hand is not
    /// the app's to show.
    fn is_on(&self) -> bool {
        let folder = self.syncing.folder();
        let started = || self.background.as_ref().is_some_and(Background::is_on);
        folder.wanted() && (!Setup::published() || started())
    }
}

#[derive(Default)]
pub(crate) struct Every {
    boxes: PathBuf,
    changed: Option<SystemTime>,
    known: Vec<Kept>,
}

impl Every {
    /// The boxes syncing is on for now.
    pub(crate) fn wanted(&mut self, app: &AppHandle) -> Vec<Kept> {
        self.boxes.clone_from(&app.state::<Shared>().boxes);
        let changed = std::fs::metadata(&self.boxes).and_then(|file| file.modified());
        let changed = changed.ok();
        if self.changed != changed {
            self.changed = changed;
            let all = saved::load(&self.boxes);
            self.known = all
                .iter()
                .filter_map(|one| Every::kept(app, one.url()))
                .collect();
        }
        let on = self.known.iter().filter(|kept| kept.is_on());
        on.cloned().collect()
    }

    fn kept(app: &AppHandle, url: &str) -> Option<Kept> {
        let syncing = Sync::with(app, url).ok()?;
        // A Flatpak has no session's services to ask.
        let background = if Sandbox::here() {
            None
        } else {
            Sync::background(url).ok()
        };
        Some(Kept {
            syncing,
            background,
        })
    }
}
