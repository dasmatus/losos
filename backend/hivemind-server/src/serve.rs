//! What this box does with each frame a paired box sends. Objects stay
//! sealed: this side never needs a person's key to keep, send or drop
//! them. Only a home box may tell a candidate to drop a person. A shared
//! folder's head goes to any paired box that asks.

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
                self.take_head(peer, &person, &head).await?;
                Ok(Vec::new())
            }
            Frame::Want { person, ids } => Ok(self.answer(&person, &ids)),
            Frame::Ask { person } => {
                let found = self.index.person(&person).await;
                let head = match found.map_err(|_| Error::Storage)? {
                    Some((Role::Shared, head)) => head,
                    _ => Vec::new(),
                };
                Ok(vec![Frame::Head { person, head }])
            }
            Frame::Objects { person, .. } if !self.takes_objects(peer, &person).await? => {
                Ok(Vec::new())
            }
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
            Frame::Cert { name, chain, key } => {
                self.hold_cert(peer, &name, &chain, &key)?;
                Ok(Vec::new())
            }
            Frame::Drop { person } => {
                if self.role(&person).await? == Some(Role::Candidate)
                    && self.sent_by_home(peer, &person).await?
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

    /// Take `head` for `person` only as a candidate, and only from the box
    /// already recorded as their home, or from the first box to name it.
    async fn take_head(&self, peer: &str, person: &str, head: &[u8]) -> Result<(), Error> {
        let fresh = match self.role(person).await? {
            None if self.standby => true,
            Some(Role::Candidate) if self.sent_by_home(peer, person).await? => false,
            _ => return Ok(()),
        };
        self.index
            .set_person(person, Role::Candidate, head)
            .await
            .map_err(|_| Error::Storage)?;
        if fresh {
            self.index
                .set_home(person, peer)
                .await
                .map_err(|_| Error::Storage)?;
        }
        Ok(())
    }

    /// Objects of a shared folder come from any paired box; a person's
    /// only from the box recorded as their home.
    async fn takes_objects(&self, peer: &str, person: &str) -> Result<bool, Error> {
        if self.role(person).await? == Some(Role::Shared) {
            return Ok(true);
        }
        self.sent_by_home(peer, person).await
    }

    /// Whether `peer` is the box recorded as `person`'s home here.
    async fn sent_by_home(&self, peer: &str, person: &str) -> Result<bool, Error> {
        let home = self
            .index
            .home_of(person)
            .await
            .map_err(|_| Error::Storage)?;
        Ok(home.as_deref() == Some(peer))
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
