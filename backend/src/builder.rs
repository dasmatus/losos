//! Build with AI: a language model on this box writes a widget or an app
//! from the owner's description. The rules are `losos_ai_core::builder`;
//! here are the thread a build runs on, the lock around the builds, the
//! clock and the `curl` that talks to Ollama.

// Ollama (`modules/builder.nix`) serves one small model on loopback. The
// owner's description, and the widget being changed, never leave the box,
// and a build costs nothing but the box's own time. A model that small
// writes a widget in minutes on a mini PC's processor, so a build runs on a
// thread of its own and the page polls it. Builds live in memory only: a
// widget goes into the editor the moment it is done, and a restart of lososd
// forgets the rest.

use std::process::Child;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

pub use losos_ai_core::builder::{
    Answer, Attempt, Best, Build, Builds, Compiled, Config, Ending, Fault, Kept, Kind, Limit,
    Reading, Ready, Refused, Repair, Request, Settings, Status, Step, StepKind, Streamed, Summary,
    Trial, TryReport,
};

mod ollama;
mod run;
#[cfg(test)]
mod tests;

use ollama::Ollama;
use run::Run;

/// The `curl` of the build running now, so the owner can stop it.
#[derive(Clone, Default)]
struct Slot(Arc<Mutex<Option<Child>>>);

impl Slot {
    fn lock(&self) -> MutexGuard<'_, Option<Child>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn kill(&self) {
        if let Some(child) = self.lock().as_mut() {
            let _ = child.kill();
        }
    }
}

#[derive(Default)]
struct Inner {
    builds: Builds,
    slot: Slot,
}

/// The builds, shared between the requests and the thread of a build.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Inner>>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs())
    }
}

/// The builder lososd serves `/api/builder*` from.
pub struct Builder {
    config: Option<Config>,
    shared: Shared,
}

impl Builder {
    #[must_use]
    pub fn new(config: Option<Config>) -> Builder {
        Builder {
            config,
            shared: Shared::default(),
        }
    }

    /// The builder as `modules/builder.nix` sets it up. No
    /// `LOSOS_BUILDER_URL`, no builder.
    #[must_use]
    pub fn from_env() -> Builder {
        Builder::new(Self::read_env())
    }

    fn read_env() -> Option<Config> {
        if crate::ai::blocked("BUILDER") {
            return None;
        }
        let settings = Settings::build()
            .url(std::env::var("LOSOS_BUILDER_URL").ok()?)
            .model(std::env::var("LOSOS_BUILDER_MODEL").ok())
            .context(std::env::var("LOSOS_BUILDER_CONTEXT").ok())
            .try_secs(std::env::var("LOSOS_BUILDER_TRY_SECS").ok())
            .done();
        Config::read(&settings)
            .inspect_err(|url| {
                tracing::warn!(%url, "LOSOS_BUILDER_URL is not on loopback; the builder is off");
            })
            .ok()
    }

    /// `GET /api/builder`: whether the model is there to ask, and the recent
    /// builds. The list is read before Ollama is asked, so the lock is never
    /// held while it answers.
    #[must_use]
    pub fn view(&self) -> Value {
        let Some(config) = &self.config else {
            return Config::off();
        };
        let builds = self.shared.lock().builds.list();
        let ready = match Ollama::new(config).models() {
            Ok(listed) => config.ready(&listed),
            Err(e) => {
                tracing::debug!(error = ?e, "the builder's model does not answer");
                Ready::Starting
            }
        };
        config.view(ready, &builds)
    }

    /// `GET /api/builder/builds/{id}`.
    #[must_use]
    pub fn build(&self, id: &str) -> Option<Build> {
        self.shared.lock().builds.get(id).cloned()
    }

    /// `POST /api/builder/builds`: start a build on a thread of its own.
    ///
    /// # Errors
    /// 409 while the box has no model or a build is running already.
    pub fn start(&self, req: Request) -> Result<Build, Refused> {
        let Some(config) = self.config.clone() else {
            return Err(Refused::new(409, "this box does not run the builder"));
        };
        let slot = Slot::default();
        let build = {
            let mut inner = self.shared.lock();
            let build = inner.builds.start(&req, Shared::now())?;
            inner.slot = slot.clone();
            build
        };
        let run = Run::build()
            .config(config)
            .req(req)
            .id(build.id().clone())
            .slot(slot)
            .shared(self.shared.clone())
            .done();
        std::thread::Builder::new()
            .name("losos-builder".into())
            .spawn(move || run.go())
            .map_err(|e| {
                tracing::error!(error = ?e, "could not start a build thread");
                self.shared.lock().builds.abandon();
                Refused::new(500, "the build could not be started")
            })?;
        Ok(build)
    }

    /// `POST /api/builder/builds/{id}/tried`: what the page's try found.
    ///
    /// # Errors
    /// 404 for a build the box does not know, 409 when it asks for no try
    /// or for another one.
    pub fn tried(&self, id: &str, trial: &str, report: TryReport) -> Result<Value, Refused> {
        self.shared.lock().builds.tried(id, trial, report)
    }

    /// `DELETE /api/builder/builds/{id}`: stop a running build.
    ///
    /// # Errors
    /// 404 for a build the box does not know.
    pub fn stop(&self, id: &str) -> Result<Build, Refused> {
        let mut inner = self.shared.lock();
        let build = inner.builds.stop(id, Shared::now())?;
        if inner.builds.runs(id) {
            inner.slot.kill();
        }
        Ok(build)
    }
}
