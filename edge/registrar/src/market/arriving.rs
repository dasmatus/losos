//! Which image uploads are still on their way in. A ticket opens for an
//! hour, but a big image on a slow line takes longer than that, so the sweep
//! that drops forgotten uploads leaves the ones still arriving alone.

use std::sync::{Arc, Mutex, PoisonError};

use super::{now_secs, Market, MarketError, MarketState, Upload};

/// The ids of the uploads being received. An id is listed once for each
/// request carrying it, so a refused second request does not unlist the first.
#[derive(Debug, Clone, Default)]
pub(super) struct Arriving(Arc<Mutex<Vec<String>>>);

/// One upload being received; dropping it takes the upload off the list.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(id, owner))]
pub(crate) struct Arrival {
    id: String,
    owner: String,
    list: Arriving,
}

impl Drop for Arrival {
    fn drop(&mut self) {
        let mut ids = self.list.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = ids.iter().position(|id| *id == self.id) {
            ids.swap_remove(at);
        }
    }
}

impl Arriving {
    fn receive(&self, upload: &Upload) -> Arrival {
        let mut ids = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ids.push(upload.id().clone());
        Arrival {
            id: upload.id().clone(),
            owner: upload.owner().clone(),
            list: self.clone(),
        }
    }

    /// Drop the uploads whose ticket lapsed with no file stored and none
    /// arriving; their ids.
    pub(super) fn sweep(&self, state: &mut MarketState, now: u64) -> Vec<String> {
        let ids = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let dropped: Vec<String> = state
            .uploads
            .values()
            .filter(|upload| !upload.stored() && !upload.ticket_open(now))
            .filter(|upload| !ids.contains(upload.id()))
            .map(|upload| upload.id().clone())
            .collect();
        for id in &dropped {
            state.uploads.remove(id);
        }
        dropped
    }
}

impl Upload {
    fn ticket_open(&self, now: u64) -> bool {
        now < self.created_at() + crate::vms::UPLOAD_TICKET_SECS
    }
}

impl Market {
    /// Start receiving the upload waiting for `ticket`, if it still waits.
    /// It is kept for as long as the answer is held.
    pub(crate) async fn receive_upload(&self, ticket: &str) -> Option<Arrival> {
        let now = now_secs();
        let state = self.state.lock().await;
        let waiting = state
            .uploads
            .values()
            .find(|upload| upload.ticket().as_deref() == Some(ticket))
            .filter(|upload| !upload.stored() && upload.ticket_open(now))?;
        Some(self.arriving.receive(waiting))
    }

    /// Drop uploads whose ticket ran out before a file began to arrive.
    /// Returns their ids, so the caller can remove any partial file.
    pub(crate) async fn sweep_uploads(&self) -> Result<Vec<String>, MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let dropped = self.arriving.sweep(&mut next, now_secs());
        if !dropped.is_empty() {
            self.commit(&mut state, next).await?;
        }
        Ok(dropped)
    }
}

#[cfg(test)]
mod tests;
