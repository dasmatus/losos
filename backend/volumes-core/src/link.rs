//! How a writer reaches one copy, whichever box holds it.

use alloc::format;
use core::future::Future;
use core::time::Duration;

use anyhow::Context as _;

use crate::clock::Clock;
use crate::message::{Message, Reply, Request};

/// One box's copies, as another box asks for them.
pub trait Link: Send + Sync + 'static {
    /// What an answer is waited for by.
    type Clock: Clock;

    /// The box's hivemind name.
    fn box_name(&self) -> &str;

    /// One request and its answer; an error is a box out of reach.
    fn ask(
        &self,
        asked: Message<Request>,
    ) -> impl Future<Output = anyhow::Result<Message<Reply>>> + Send;

    /// How long an answer may take before the box counts as gone. A disk
    /// that has to spin up answers within it.
    #[must_use]
    fn patience(&self) -> Duration {
        Duration::from_secs(5)
    }

    /// [`Link::ask`] within [`Link::patience`].
    fn ask_soon(
        &self,
        asked: impl Into<Message<Request>> + Send,
    ) -> impl Future<Output = anyhow::Result<Message<Reply>>> + Send {
        let asked = asked.into();
        async move {
            Self::Clock::within(self.patience(), self.ask(asked))
                .await
                .with_context(|| format!("{} does not answer", self.box_name()))?
        }
    }
}
