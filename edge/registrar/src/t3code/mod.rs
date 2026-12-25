//! T3 Code runs on the edge and its agents on the boxes (`losos.t3code`).
//!
//! The door is a unix socket that only T3's user opens. Each connection is one
//! agent session: `losos-t3-core` picks a listed box, and the door reaches the
//! worker there through the box's tunnel and copies bytes.

use std::sync::Arc;
use std::time::Instant;

use miette::Result;
use tokio::task::JoinHandle;

mod boxes;
mod carry;
mod door;
mod opts;
mod refusal;
mod status;
mod worker;

#[cfg(test)]
mod tests;

pub use losos_t3_core::Secret;
pub use opts::T3Opts;
pub use status::T3View;

use crate::config::TenantView;
use boxes::Boxes;
use door::Door;

/// The door, its boxes and T3's own state, while the edge runs.
pub(crate) struct T3Code {
    opts: T3Opts,
    boxes: Arc<Boxes>,
    door: JoinHandle<()>,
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
        })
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
