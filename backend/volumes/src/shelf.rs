//! The copies one box holds, a file each, and the box's answers about
//! them. A copy takes writes only from the box and epoch it last promised,
//! so a writer that lost its place can change nothing.

mod names;

use std::collections::HashMap;
use std::os::unix::fs::MetadataExt as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::block::Version;
use crate::message::{Message, Reply, Request};
use crate::record::Record;
use crate::state::State;
use crate::store::Store;

/// A copy in use and when its writer was last heard.
#[derive(losos_fields::Fields)]
#[fields(
    get(store, turn, gone),
    copy(heard),
    set(heard, turn, gone),
    edit(store)
)]
pub(crate) struct Held {
    store: Store,
    heard: Option<Instant>,
    /// The copying that may put blocks aside here.
    turn: Option<u64>,
    /// Its file was deleted, for whoever still waits for this copy.
    gone: bool,
}

/// The folder of this box's copies.
#[derive(losos_fields::Fields)]
#[fields(get(root, held), copy(lease), edit(held))]
pub struct Shelf {
    root: PathBuf,
    /// How long a silent writer keeps its place.
    lease: Duration,
    held: Mutex<Copies>,
    since: Instant,
}

/// The copies in use, by volume, each with its volume's id. The id never
/// changes, so asking for it waits for nobody who uses the copy.
pub(crate) type Copies = HashMap<String, (String, Arc<Mutex<Held>>)>;

impl Shelf {
    #[must_use]
    pub fn new(root: PathBuf, lease: Duration) -> Self {
        Self {
            root,
            lease,
            held: Mutex::default(),
            since: Instant::now(),
        }
    }

    /// How long this box has been answering for its copies.
    pub(crate) fn up_for(&self) -> Duration {
        self.since.elapsed()
    }

    pub(crate) fn file(&self, name: &str) -> PathBuf {
        self.root.join(format!("{name}.volume"))
    }

    /// Free bytes where the copies are kept.
    #[must_use]
    pub fn free(&self) -> u64 {
        rustix::fs::statvfs(&self.root).map_or(0, |disk| disk.f_bavail * disk.f_frsize)
    }

    /// Bytes the copies take on the disk, their journals included.
    #[must_use]
    pub fn used(&self) -> u64 {
        let files = std::fs::read_dir(&self.root).into_iter().flatten();
        let sizes = files.filter_map(|file| Some(file.ok()?.metadata().ok()?.blocks() * 512));
        sizes.sum()
    }

    /// The copy of `name`, opened on first use. Its last writer counts as
    /// just heard: this box may have been away for less than its lease.
    fn copy_of(&self, name: &str) -> anyhow::Result<Option<Arc<Mutex<Held>>>> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        self.held_in(&mut held, name)
    }

    pub(crate) fn held_in(
        &self,
        held: &mut Copies,
        name: &str,
    ) -> anyhow::Result<Option<Arc<Mutex<Held>>>> {
        if let Some((_, found)) = held.get(name) {
            return Ok(Some(found.clone()));
        }
        let file = self.file(name);
        if !Record::valid_name(name) {
            return Ok(None);
        }
        anyhow::ensure!(!self.is_old(name)?, "{name} is being moved to a new file");
        if !file.exists() {
            return Ok(None);
        }
        let store = Store::open(&file)?;
        let id = store.owner()?.0.into_id();
        let copy = Arc::new(Mutex::new(Held::new(store, Some(Instant::now()))));
        held.insert(name.to_string(), (id.clone(), copy.clone()));
        Ok(Some(copy))
    }

    /// Answer `peer`. What fails here is told, not returned: the asking
    /// box treats it as a copy out of reach.
    #[must_use]
    pub fn answer(&self, peer: &str, asked: Message<Request>) -> Message<Reply> {
        self.act(peer, asked).unwrap_or_else(|error| {
            let why = format!("{error:#}");
            Reply::Refused { why }.into()
        })
    }

    fn act(&self, peer: &str, asked: Message<Request>) -> anyhow::Result<Message<Reply>> {
        let (head, blocks) = asked.into_parts();
        match head {
            Request::About => anyhow::bail!("a shelf does not know its box"),
            Request::List => {
                let mut records = Vec::new();
                for name in self.names()? {
                    records.extend(self.record(&name)?);
                }
                Ok(Reply::Volumes { records }.into())
            }
            Request::Find { name } => {
                let state = self.state(&name)?;
                Ok(Reply::Found { state }.into())
            }
            Request::Deleted { id } if self.was_deleted(&id) => Ok(Reply::Done {
                version: Version::default(),
            }
            .into()),
            Request::Deleted { .. } => Ok(Reply::Missing.into()),
            Request::Create { record } => self.create(&record).map(Message::from),
            Request::Remove { volume } => self.remove(&volume).map(Message::from),
            other => {
                let Some(volume) = other.volume() else {
                    anyhow::bail!("a request with no volume");
                };
                anyhow::ensure!(*volume.writer() == peer, "a request in another box's name");
                let Some(copy) = self.copy_of(volume.name())? else {
                    return Ok(Reply::Missing.into());
                };
                let mut copy = copy.lock().unwrap_or_else(PoisonError::into_inner);
                copy.act(&other, &blocks, self.lease)
            }
        }
    }

    fn record(&self, name: &str) -> anyhow::Result<Option<Record>> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_old(name)? {
            return Ok(Some(self.look_old(name)?.owner()?.0));
        }
        let Some(copy) = self.held_in(&mut held, name)? else {
            return Ok(None);
        };
        drop(held);
        let copy = copy.lock().unwrap_or_else(PoisonError::into_inner);
        let there = !copy.gone;
        Ok(there.then_some(copy.owner(self.lease)?.0))
    }

    pub(crate) fn state(&self, name: &str) -> anyhow::Result<Option<State>> {
        let Some(copy) = self.copy_of(name)? else {
            return Ok(None);
        };
        let mut copy = copy.lock().unwrap_or_else(PoisonError::into_inner);
        copy.state(self.lease)
    }
}

impl Held {
    pub(crate) fn new(store: Store, heard: Option<Instant>) -> Self {
        Self {
            store,
            heard,
            turn: None,
            gone: false,
        }
    }
}
