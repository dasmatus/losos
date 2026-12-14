//! What this box does with each frame a paired box sends. Objects stay
//! sealed: this side never needs a person's key to keep, send or drop
//! them. Only a home box may tell a candidate to drop a person.

use std::path::PathBuf;

use losos_hivemind::{Error, Store};

use crate::files::FileStore;
use crate::frames::Frame;
use crate::index::{Index, Role};

/// The largest batch of objects one answer carries, in bytes.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Batch {
    Bytes = 8 * 1024 * 1024,
}

/// This box's objects and index, as the link loop sees them.
pub struct Boxes<'a> {
    pub root: PathBuf,
    pub index: &'a Index,
    /// Whether this box shares its storage, and so takes in other
    /// people's data as a candidate.
    pub standby: bool,
}

impl Boxes<'_> {
    /// Apply one frame from `peer`; what to send back, if anything.
    ///
    /// # Errors
    /// [`Error::Storage`] when the index or the files fail.
    pub async fn handle(&self, peer: &str, frame: Frame) -> Result<Vec<Frame>, Error> {
        match frame {
            Frame::Head { person, head } => {
                let role = self.role(&person).await?.unwrap_or(Role::Candidate);
                if role == Role::Candidate && self.standby {
                    self.index
                        .set_person(&person, role, &head)
                        .await
                        .map_err(|_| Error::Storage)?;
                    self.index
                        .set_home(&person, peer)
                        .await
                        .map_err(|_| Error::Storage)?;
                }
                Ok(Vec::new())
            }
            Frame::Want { person, ids } => Ok(self.answer(&person, &ids)),
            Frame::Objects { person, .. } if self.role(&person).await?.is_none() => Ok(Vec::new()),
            Frame::Objects { person, objects } => {
                let mut store = FileStore::new(&self.root, &person);
                let mut bytes = 0i64;
                for (id, sealed) in objects {
                    bytes += i64::try_from(sealed.len()).unwrap_or(i64::MAX);
                    store.put(id, sealed)?;
                }
                self.index
                    .add_usage(&person, bytes)
                    .await
                    .map_err(|_| Error::Storage)?;
                Ok(Vec::new())
            }
            Frame::Drop { person } => {
                let home = self
                    .index
                    .home_of(&person)
                    .await
                    .map_err(|_| Error::Storage)?;
                if self.role(&person).await? == Some(Role::Candidate)
                    && home.as_deref() == Some(peer)
                {
                    FileStore::new(&self.root, &person)
                        .drop_all()
                        .map_err(|_| Error::Storage)?;
                    self.index
                        .forget(&person)
                        .await
                        .map_err(|_| Error::Storage)?;
                }
                Ok(Vec::new())
            }
        }
    }

    async fn role(&self, person: &str) -> Result<Option<Role>, Error> {
        Ok(self
            .index
            .person(person)
            .await
            .map_err(|_| Error::Storage)?
            .map(|(r, _)| r))
    }

    /// The objects asked for that this box holds, in batches, then an
    /// empty batch to end the answer.
    fn answer(&self, person: &str, ids: &[losos_hivemind::ObjectId]) -> Vec<Frame> {
        let store = FileStore::new(&self.root, person);
        let mut frames = Vec::new();
        let (mut batch, mut size) = (Vec::new(), 0usize);
        for id in ids {
            let Some(sealed) = store.get(id) else {
                continue;
            };
            size += sealed.len();
            batch.push((*id, sealed));
            if size >= Batch::Bytes as usize {
                frames.push(Frame::Objects {
                    person: person.into(),
                    objects: std::mem::take(&mut batch),
                });
                size = 0;
            }
        }
        if !batch.is_empty() {
            frames.push(Frame::Objects {
                person: person.into(),
                objects: batch,
            });
        }
        // The empty frame ends the answer: ids missing here are not in it.
        frames.push(Frame::Objects {
            person: person.into(),
            objects: Vec::new(),
        });
        frames
    }
}
