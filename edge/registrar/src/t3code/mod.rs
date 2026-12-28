//! T3 Code runs on the edge and its agents on the boxes (`losos.t3code`).
//!
//! The door is a unix socket that only T3's user opens. Each connection is one
//! agent session: `losos-t3-core` picks a listed box, and the door reaches the
//! worker there through the box's tunnel and copies bytes.

use std::sync::Arc;
use std::time::Instant;

use losos_t3_core::EnvAsk;
use miette::Result;
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;

mod boxes;
mod carry;
mod door;
mod env;
mod opts;
mod refusal;
mod status;
mod worker;

#[cfg(test)]
mod tests;

pub use losos_t3_core::Secret;
pub use opts::T3Opts;
pub use status::T3View;

pub(crate) use env::{EnvError, EnvReply};

use crate::config::TenantView;
use boxes::Boxes;
use door::Door;
use env::EnvBridge;

/// Environment requests allowed in flight at once.
#[repr(usize)]
enum EnvSlots {
    InFlight = 32,
}

/// The door, its boxes and T3's own state, while the edge runs.
pub(crate) struct T3Code {
    opts: T3Opts,
    boxes: Arc<Boxes>,
    door: JoinHandle<()>,
    env_slots: Semaphore,
}

impl T3Code {
    /// Open the socket and serve it until this is dropped.
    ///
    /// # Errors
    /// The socket cannot be made.
    pub(crate) fn open(opts: &T3Opts) -> Result<Self> {
        let boxes = Arc::new(Boxes::new(opts));
        let door = Door::bind(opts.socket(), Arc::clone(&boxes))?;
        Ok(Self {
            opts: opts.clone(),
            boxes,
            door: tokio::spawn(door.run()),
            env_slots: Semaphore::new(EnvSlots::InFlight as usize),
        })
    }

    /// Run one environment request, pinned to `target` or balanced across the
    /// boxes, for a box that is listed.
    ///
    /// # Errors
    /// See [`EnvError`].
    pub(crate) async fn env(
        &self,
        caller: &str,
        target: Option<&str>,
        key: &str,
        ask: EnvAsk,
    ) -> Result<EnvReply, EnvError> {
        let Ok(_slot) = self.env_slots.acquire().await else {
            return Err(EnvError::Protocol(
                "the environment queue is closed".to_string(),
            ));
        };
        EnvBridge::run(&self.boxes, caller, target, key, ask).await
    }

    /// Keep what a box said of its load in a heartbeat.
    pub(crate) fn note(&self, id: &str, load: Option<u32>) {
        self.boxes.note(id, load, Instant::now());
    }

    /// Give each listed box among `live` the tunnel service its worker is
    /// reached at, and forget the boxes that are not there any more.
    pub(crate) fn assign(&self, live: &mut [TenantView]) {
        self.boxes.assign(live);
    }

    /// What box `id` may know, `None` for one that is not listed.
    pub(crate) async fn view(&self, id: &str) -> Option<T3View> {
        let share = self.boxes.share(id, Instant::now())?;
        Some(T3View::new(self.opts.status_file(), share).await)
    }
}

impl Drop for T3Code {
    fn drop(&mut self) {
        self.door.abort();
    }
}
