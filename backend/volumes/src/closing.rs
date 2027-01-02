//! Letting go of volumes: when their last container stops, when Docker
//! restarts, when another box took one over, and when this service ends.

use std::time::Duration;

use tokio::sync::MutexGuard;

use crate::device::Device;
use crate::mounts::{Active, Mounts};

impl Active {
    /// Disconnect the disk and let other boxes write the volume.
    async fn let_go(&self) {
        if let Err(error) = self.device().disconnect().await {
            tracing::warn!("{}: {error:#}", self.record().name());
        }
        self.tending().abort();
        self.writer().release().await;
    }
}

impl Mounts {
    /// One container is done with the volume; the last one unmounts it.
    ///
    /// # Errors
    /// Something still uses it. The next [`Mounts::sweep`] tries again.
    pub async fn unmount(&self, name: &str, user: &str) -> anyhow::Result<()> {
        let slot = self.slot(name).await;
        let mut slot = slot.lock().await;
        let Some(active) = slot.as_mut() else {
            return Ok(());
        };
        active.users_mut().remove(user);
        if active.users().is_empty() {
            self.close(&mut slot).await?;
        }
        Ok(())
    }

    /// Unmount, so the kernel writes out what it holds, then let go. With
    /// too few copies in reach that write would wait for ever; after half
    /// a minute what was never flushed is given up.
    async fn close(&self, slot: &mut MutexGuard<'_, Option<Active>>) -> anyhow::Result<()> {
        let Some(active) = slot.as_ref() else {
            return Ok(());
        };
        let at = self.mounted_at(active);
        let mut unmounting = std::pin::pin!(Device::unmount(&at));
        let soon = tokio::time::timeout(Duration::from_secs(30), &mut unmounting).await;
        if let Ok(done) = soon {
            done?;
        } else {
            tracing::error!(
                "{}: too few copies to unmount cleanly",
                active.record().name()
            );
            active.writer().give_up();
            unmounting.await?;
        }
        active.let_go().await;
        tracing::info!("{}: unmounted", active.record().name());
        **slot = None;
        Ok(())
    }

    /// Take the volume of an account that was switched off from whoever
    /// still uses it. Their last writes are kept, and then the disk goes.
    async fn expel(&self, slot: &mut MutexGuard<'_, Option<Active>>) {
        let Err(busy) = self.close(slot).await else {
            return;
        };
        let Some(active) = slot.as_ref() else {
            return;
        };
        tracing::warn!("{}: taken away in use: {busy:#}", active.record().name());
        if let Err(error) = Device::sync(&self.mounted_at(active)).await {
            tracing::error!("{}: writes are lost: {error:#}", active.record().name());
        }
        self.drop_lost(slot).await;
    }

    /// Drop a volume another box writes now: its mount only errs.
    pub(crate) async fn drop_lost(&self, slot: &mut MutexGuard<'_, Option<Active>>) {
        if let Some(active) = slot.take() {
            Device::detach(&self.mounted_at(&active)).await;
            active.let_go().await;
        }
    }

    /// Docker started anew for `account`: none of its containers runs.
    pub async fn forget(&self, account: &str) {
        for slot in self.all().await {
            let mut slot = slot.lock().await;
            let Some(active) = slot.as_mut().filter(|active| *active.account() == account) else {
                continue;
            };
            // The box's own mounts are not Docker's to end.
            active.users_mut().retain(|user| user.starts_with("box:"));
            if !active.users().is_empty() {
                continue;
            }
            if let Err(error) = self.close(&mut slot).await {
                tracing::warn!("{error:#}");
            }
        }
    }

    /// Close what nobody uses any more, or an account that was switched
    /// off, and drop what was lost.
    pub async fn sweep(&self) {
        for slot in self.all().await {
            // One being mounted or closed right now is not for the sweep.
            let Ok(mut slot) = slot.try_lock() else {
                continue;
            };
            let Some(active) = slot.as_ref() else {
                continue;
            };
            if active.writer().is_over() {
                self.drop_lost(&mut slot).await;
            } else if !self.admitted(active.account()) {
                self.expel(&mut slot).await;
            } else if active.users().is_empty() {
                if let Err(error) = self.close(&mut slot).await {
                    tracing::warn!("{error:#}");
                }
            }
        }
    }

    /// Unmount everything: the service is stopping.
    pub async fn close_all(&self) {
        for slot in self.all().await {
            let mut slot = slot.lock().await;
            if let Err(error) = self.close(&mut slot).await {
                tracing::error!("{error:#}");
                self.drop_lost(&mut slot).await;
            }
        }
    }
}
