//! Bringing a copy back into step: its box was off, or missed a commit.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use anyhow::Context as _;

use crate::copying::Copying;
use crate::link::Link;
use crate::writer::{Inner, Writer};

impl<Port: Link> Inner<Port> {
    /// Bring back every copy that can be, copying where one is behind.
    pub(crate) async fn rejoin_all(&mut self) {
        let all: Vec<usize> = (0..self.slots.len()).collect();
        for place in self.rejoin(&all).await {
            let caught = match self.copying(place) {
                Ok(ports) => {
                    let begun = Copying::begin(ports, self.holder.clone(), self.turn()).await;
                    match begun {
                        Ok(copying) => copying.finish().await,
                        Err(error) => Err(error),
                    }
                }
                Err(error) => Err(error),
            };
            self.caught_up(place, &caught);
        }
    }

    /// A number no copying of this writer had before.
    fn turn(&self) -> u64 {
        self.turns.fetch_add(1, Ordering::Relaxed)
    }

    fn copying(&self, place: usize) -> anyhow::Result<(Arc<Port>, Arc<Port>)> {
        let source = self.slots.iter().find(|slot| slot.in_step.get());
        let source = source.context("no copy in step to copy from")?;
        let target = self.slots.get(place).context("no such copy")?;
        Ok((source.port.clone(), target.port.clone()))
    }

    fn caught_up(&self, place: usize, caught: &anyhow::Result<()>) {
        let Some(slot) = self.slots.get(place) else {
            return;
        };
        slot.in_step.set(caught.is_ok());
        let (volume, name) = (&self.record.name, slot.port.box_name());
        match caught {
            Ok(()) => tracing::info!("{volume}: the copy on {name} caught up"),
            Err(error) => tracing::warn!("{volume}: {name} did not catch up: {error:#}"),
        }
    }
}

impl<Port: Link> Writer<Port> {
    /// Bring the copy at `place` back while the volume stays in use; only
    /// the last few blocks are copied with the writer held still.
    pub(crate) async fn catch_up_beside(&self, place: usize) {
        let (ports, volume, turn) = {
            let inner = self.inner.read().await;
            (inner.copying(place), inner.holder.clone(), inner.turn())
        };
        let begun = match ports {
            Ok(ports) => Copying::begin(ports, volume, turn).await,
            Err(error) => Err(error),
        };
        let inner = self.inner.write().await;
        // A flush that needed the copy meanwhile brought it back itself.
        if inner.slots.get(place).is_none_or(|slot| slot.in_step.get()) {
            return;
        }
        let caught = match begun {
            Ok(copying)
                if inner.slots.iter().any(|slot| {
                    slot.in_step.get() && slot.port.box_name() == copying.source.box_name()
                }) =>
            {
                copying.finish().await
            }
            Ok(_) => Err(anyhow::anyhow!("the copy it came from went away")),
            Err(error) => Err(error),
        };
        inner.caught_up(place, &caught);
    }
}
