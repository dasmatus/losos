//! What a peer may see of a share: its listing, a file's facts, a read.

use super::db::{OutState, Outgoing};
use super::{store_err, Mesh, MeshError};
use crate::cloud::collab::store::{FileId, FileInfo};
use losos_cloud_core::mesh::FileReply;
use serde_json::Value;

impl Mesh {
    /// A shared folder's entries, for a peer.
    pub(super) fn peer_list(
        &self,
        peer: &str,
        share: &str,
        folder: Option<FileId>,
    ) -> Result<Value, MeshError> {
        let s = self.usable(share, peer)?;
        let folder = folder.unwrap_or(*s.file_id());
        if !s.folder() || !self.within(&s, folder) {
            return Err(MeshError::NotFound);
        }
        let mut items = self.hub.store().list(folder).map_err(store_err)?;
        for i in &mut items {
            // Another box has no use for this box's login names.
            i.set_owner(String::new());
        }
        serde_json::to_value(items).map_err(store_err)
    }

    /// One file of a share, described for a peer.
    pub(super) fn peer_stat(
        &self,
        peer: &str,
        share: &str,
        file: FileId,
    ) -> Result<Value, MeshError> {
        let s = self.usable(share, peer)?;
        if !self.within(&s, file) {
            return Err(MeshError::NotFound);
        }
        let mut info = self
            .hub
            .store()
            .stat(file)
            .map_err(store_err)?
            .ok_or(MeshError::NotFound)?;
        info.set_owner(String::new());
        serde_json::to_value(info).map_err(store_err)
    }

    /// A file of a share, read whole for a peer.
    pub(super) async fn peer_read(
        &self,
        peer: &str,
        share: &str,
        file: FileId,
    ) -> Result<Value, MeshError> {
        let s = self.usable(share, peer)?;
        if !self.within(&s, file) {
            return Err(MeshError::NotFound);
        }
        let store = self.hub.store().clone();
        let read =
            tokio::task::spawn_blocking(move || -> Result<(FileInfo, Vec<u8>), MeshError> {
                let info = store
                    .stat(file)
                    .map_err(store_err)?
                    .ok_or(MeshError::NotFound)?;
                if info.folder() {
                    return Err(MeshError::NotFound);
                }
                if info.size() > FileReply::limit() {
                    return Err(MeshError::TooLarge);
                }
                Ok((info, store.read(file).map_err(store_err)?))
            })
            .await
            .map_err(store_err)??;
        Ok(FileReply::encode(read.0.name(), read.0.size(), &read.1))
    }

    pub(super) fn sent_to(&self, share: &str, peer: &str) -> Option<Outgoing> {
        self.db.outgoing(share).filter(|s| *s.remote() == peer)
    }

    /// A share `peer` may use now. Opening a share it never answered counts
    /// as accepting it: the answer may have been lost while out of reach.
    pub(super) fn usable(&self, share: &str, peer: &str) -> Result<Outgoing, MeshError> {
        let mut s = self.sent_to(share, peer).ok_or(MeshError::NotFound)?;
        match s.state() {
            OutState::Declined => Err(MeshError::Forbidden),
            OutState::Accepted => Ok(s),
            OutState::Pending | OutState::Unsent => {
                self.db
                    .set_out_state(share, OutState::Accepted)
                    .map_err(store_err)?;
                s.set_state(OutState::Accepted);
                Ok(s)
            }
        }
    }

    // ── Background ────────────────────────────────────────────────────
}
