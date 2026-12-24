//! Opening this box's copies of documents other boxes share with it.

use super::{store_err, Mesh, MeshError};
use crate::cloud::collab::hub::{Doc, DocKey};
use crate::cloud::collab::room::Access;
use crate::cloud::collab::store::{FileId, Perm};
use losos_states::State;
use std::sync::Arc;

impl Mesh {
    /// Open this box's copy of a shared text file for `login`, and keep it
    /// in step with the owner's box while anyone has it open.
    pub(crate) async fn open_copy(
        self: &Arc<Self>,
        login: &str,
        id: &str,
        file: FileId,
    ) -> Result<(Arc<Doc>, Access), MeshError> {
        let s = self.incoming_of(login, id)?;
        if s.state != State::Accepted {
            return Err(MeshError::Forbidden);
        }
        let doc = self.open_kept(id, file).await?;
        let access = if s.perm == Perm::Edit {
            Access::Write
        } else {
            Access::Read
        };
        self.keep(s, file, doc.clone());
        Ok((doc, access))
    }

    /// Open a copy, unless its share is taken back meanwhile. Taking back
    /// deletes the share's row first and drops its copies second, so a row
    /// still here once the document is open means the drop will find it.
    pub(super) async fn open_kept(&self, share: &str, file: FileId) -> Result<Arc<Doc>, MeshError> {
        let doc = self.hub.open(DocKey::Copy(share.into(), file)).await?;
        if self.db.taken_back(share).map_err(store_err)? {
            self.hub.drop_copies(share);
            return Err(MeshError::NotFound);
        }
        Ok(doc)
    }
}
