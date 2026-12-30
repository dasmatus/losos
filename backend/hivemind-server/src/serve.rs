//! What this box does with each frame a paired box sends. Objects stay
//! sealed: this side never needs a person's key to keep, send or drop
//! them. Only a home box may tell a candidate to drop a person. A shared
//! folder's head goes to any paired box that asks.

use std::path::PathBuf;

use losos_hivemind::{Error, Store};
use losos_hivemind_server_core::admission::{HeadTaken, Standing};
use losos_hivemind_server_core::batches::Batches;

use crate::files::FileStore;
use crate::frames::Frame;
use crate::index::{Index, Role};
use crate::words::Words;

/// This box's objects and index, as the link loop sees them.
#[derive(losos_fields::Fields)]
#[fields(get(root, standby), build)]
pub struct Boxes<'a> {
    root: PathBuf,
    index: &'a Index,
    /// Whether this box shares its storage, and so takes in other
    /// people's data as a candidate.
    standby: bool,
    words: &'a Words,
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
                let head = Standing::told_head(found.map_err(|_| Error::Storage)?);
                Ok(vec![Frame::Head { person, head }])
            }
            Frame::Objects { person, .. } if !self.standing(&person).await?.takes_objects(peer) => {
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
            Frame::Hear { topic } => Ok(vec![self.words.answer(topic)]),
            // An answer nobody asked for.
            Frame::Word { .. } => Ok(Vec::new()),
            Frame::Drop { person } => {
                if self.standing(&person).await?.takes_drop(peer) {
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

    /// Take `head` for `person` where [`Standing::takes_head`] lets `peer`.
    async fn take_head(&self, peer: &str, person: &str, head: &[u8]) -> Result<(), Error> {
        let taken = self.standing(person).await?.takes_head(peer, self.standby);
        if taken == HeadTaken::No {
            return Ok(());
        }
        self.index
            .set_person(person, Role::Candidate, head)
            .await
            .map_err(|_| Error::Storage)?;
        if taken == HeadTaken::First {
            self.index
                .set_home(person, peer)
                .await
                .map_err(|_| Error::Storage)?;
        }
        Ok(())
    }

    /// How this box has `person`. Only a hive here may have a home box, so
    /// the index is not asked for one otherwise.
    async fn standing(&self, person: &str) -> Result<Standing, Error> {
        let found = self.index.person(person).await;
        let role = found.map_err(|_| Error::Storage)?.map(|(role, _)| role);
        let home = match role {
            None | Some(Role::Shared) => None,
            Some(_) => {
                let home = self.index.home_of(person).await;
                home.map_err(|_| Error::Storage)?
            }
        };
        Ok(Standing::new(role, home))
    }

    /// The objects asked for that this box holds, in batches, then an
    /// empty batch to end the answer.
    fn answer(&self, person: &str, ids: &[losos_hivemind::ObjectId]) -> Vec<Frame> {
        let store = FileStore::new(&self.root, person);
        let mut batches = Batches::of(person);
        for id in ids {
            if let Some(sealed) = store.get(id) {
                batches.add(*id, sealed);
            }
        }
        batches.finish()
    }
}
