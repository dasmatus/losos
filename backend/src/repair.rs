//! Repairing broken apps and Store services with OpenCode. The rules are
//! `losos_repair_core`; here are the thread, the files, the Docker daemons
//! and the unit that runs OpenCode in its own container
//! (`modules/repair.nix`).

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use losos_repair_core::{Hands as _, Kind, Model, Repair};
use serde_json::{json, Value};

mod compose_file;
mod fetch;
mod job;
mod logs;
mod on_box;
mod opencode;
mod outcome;
mod own_api;
mod settings;
mod shelf;
mod store_record;
#[cfg(test)]
mod tests;
mod undo;

pub(crate) use on_box::OnBox;
pub(crate) use own_api::OwnApi;
use settings::Settings;

/// How long the thread waits between two looks at the services.
enum Pace {
    /// Seconds.
    Look = 300,
    /// Attempts the page is sent.
    Shown = 30,
}

/// Why a repair was not started.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum NotStarted {
    #[error("Repairs with OpenCode are off. Turn them on in Settings, under AI.")]
    Off,
    #[error("The box is repairing a service already.")]
    Busy,
    #[error("This service is still starting. Wait for it to finish, then try again.")]
    Starting,
    #[error("There is no such service, or its settings are a file only a person changes.")]
    Unknown,
    /// Until this unix time.
    #[error("The limit for repairs is reached.")]
    Paused(&'static str, u64),
}

/// One service somebody asked to have repaired.
type Wanted = (Kind, String);

/// The repairs lososd serves `/api/repairs` from.
pub(crate) struct Repairs {
    hands: Arc<OnBox>,
    settings: Option<Settings>,
    wanted: Mutex<Option<Sender<Wanted>>>,
    /// The service being repaired, or about to be.
    current: Mutex<Option<Wanted>>,
}

impl Repairs {
    pub(crate) fn new(hands: OnBox) -> Arc<Self> {
        Arc::new(Self {
            hands: Arc::new(hands),
            settings: Settings::from_env(),
            wanted: Mutex::new(None),
            current: Mutex::new(None),
        })
    }

    /// Starts the thread. One that is off still ends a change that was being
    /// tried when it was turned off, which asks OpenCode nothing.
    pub(crate) fn start(self: &Arc<Self>) {
        let (sender, receiver) = std::sync::mpsc::channel();
        *self.wanted.lock().unwrap_or_else(PoisonError::into_inner) = Some(sender);
        let repairs = Arc::clone(self);
        let spawned = std::thread::Builder::new()
            .name("lososd-repair".into())
            .spawn(move || repairs.work(&receiver));
        if let Err(error) = spawned {
            tracing::error!(%error, "the repair thread did not start");
        }
    }

    fn work(&self, wanted: &Receiver<Wanted>) {
        self.take_up();
        let Some(settings) = &self.settings else {
            return;
        };
        loop {
            match wanted.recv_timeout(Duration::from_secs(Pace::Look as u64)) {
                Ok((kind, id)) => self.repair(kind, &id, true),
                Err(RecvTimeoutError::Timeout) if settings.automatic() => self.look(),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// A restart of lososd in the middle of an attempt.
    fn take_up(&self) {
        let repair = Repair::new(&*self.hands);
        if let Some((kind, id)) = self.hands.unfinished() {
            self.set_current(Some((kind, id.clone())));
            repair.resume(kind, &id);
            self.set_current(None);
        } else {
            repair.interrupted();
        }
    }

    /// Repairs the first broken service that is due, unless the box is short
    /// of memory.
    fn look(&self) {
        if crate::tag::queue::memory_pressure() {
            return;
        }
        let now = self.hands.now();
        let due = self.hands.broken().into_iter().find(|(kind, id)| {
            let service = self.hands.service(*kind, id);
            service.is_some_and(|service| self.hands.book(|book| book.is_due(&service, now)))
        });
        if let Some((kind, id)) = due {
            self.repair(kind, &id, false);
        }
    }

    fn repair(&self, kind: Kind, id: &str, by_hand: bool) {
        self.set_current(Some((kind, id.to_string())));
        Repair::new(&*self.hands).run(kind, id, by_hand);
        self.set_current(None);
    }

    fn set_current(&self, wanted: Option<Wanted>) {
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = wanted;
    }

    /// `POST /api/repairs`: repair this one now.
    pub(crate) fn ask(&self, kind: Kind, id: &str, lang: &str) -> Result<(), NotStarted> {
        if self.settings.is_none() {
            return Err(NotStarted::Off);
        }
        self.hands.service(kind, id).ok_or(NotStarted::Unknown)?;
        if self.hands.is_starting(kind, id) {
            return Err(NotStarted::Starting);
        }
        let now = self.hands.now();
        if let Some(pause) = self.hands.book(|book| book.paused_for(kind, id, now)) {
            return Err(NotStarted::Paused(pause.code(), pause.until()));
        }
        let mut current = self.current.lock().unwrap_or_else(PoisonError::into_inner);
        if current.is_some() {
            return Err(NotStarted::Busy);
        }
        self.hands.book(|book| book.set_lang(lang.to_string()));
        let wanted = self.wanted.lock().unwrap_or_else(PoisonError::into_inner);
        let sent = wanted
            .as_ref()
            .map(|wanted| wanted.send((kind, id.to_string())));
        if !matches!(sent, Some(Ok(()))) {
            return Err(NotStarted::Off);
        }
        *current = Some((kind, id.to_string()));
        Ok(())
    }

    /// `GET /api/repairs`: the limits, what is being repaired and what was.
    pub(crate) fn view(&self) -> Value {
        let now = self.hands.now();
        let current = self
            .current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        self.hands.book(|book| {
            let models = Model::all()
                .map(|model| json!({ "id": model.id(), "until": book.rests().until(model, now) }));
            let shown = book.attempts().iter().rev().take(Pace::Shown as usize);
            json!({
                "enabled": self.settings.is_some(),
                "automatic": self.settings.as_ref().is_some_and(Settings::automatic),
                "asksLeft": book.asks_left(now),
                "paused": book.paused(now).map(losos_repair_core::Pause::view),
                "models": models,
                "running": current.map(|(kind, id)| json!({ "kind": kind.as_str(), "id": id })),
                "attempts": shown.map(losos_repair_core::Attempt::view).collect::<Vec<_>>(),
            })
        })
    }
}
