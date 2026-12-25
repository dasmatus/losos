//! The boxes in reach, and finding the volumes they hold copies of.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, ensure};
use futures_util::future::join_all;

use crate::link::Link as _;
use crate::message::{Reply, Request};
use crate::naming::Clash;
use crate::record::Record;
use crate::relay::Relay;
use crate::state::{About, State};

/// This box and the ones it is paired with, as they answered just now.
pub struct Places {
    pub me: About,
    pub(crate) others: Vec<About>,
    /// Paired boxes that did not answer.
    pub(crate) away: Vec<String>,
    socket: PathBuf,
}

impl Places {
    /// Ask this box's hivemind and every paired box about themselves.
    ///
    /// # Errors
    /// This box's hivemind does not answer.
    pub async fn look(socket: &Path) -> anyhow::Result<Self> {
        let me = Self::about(&Relay::here(socket)).await?;
        let asks = me.peers.iter().map(|name| async {
            let about = Self::about(&Relay::to(socket, name, &me.name)).await;
            // One that answers as another box is none to count on.
            let itself = about.ok().filter(|about| about.name == *name);
            itself.ok_or_else(|| name.clone())
        });
        let (mut others, mut away) = (Vec::new(), Vec::new());
        for answer in join_all(asks).await {
            match answer {
                Ok(about) => others.push(about),
                Err(name) => away.push(name),
            }
        }
        Ok(Self {
            me,
            others,
            away,
            socket: socket.to_path_buf(),
        })
    }

    async fn about(relay: &Relay) -> anyhow::Result<About> {
        match relay.ask_soon(Request::About).await?.head {
            Reply::About(about) => Ok(about),
            other => bail!("{other:?}"),
        }
    }

    pub(crate) fn link(&self, name: &str) -> Relay {
        Relay::to(&self.socket, name, &self.me.name)
    }

    /// The links to a volume's copies, this box's own first: reads take
    /// the first that answers.
    #[must_use]
    pub fn links(&self, record: &Record) -> Vec<Relay> {
        let mut names: Vec<&String> = record.boxes.iter().collect();
        names.sort_by_key(|name| **name != self.me.name);
        names.into_iter().map(|name| self.link(name)).collect()
    }

    /// Every volume a box in reach holds a copy of, by name.
    pub async fn list(&self) -> Vec<Record> {
        let asks = self.reached().map(|about| async {
            let answer = self.link(&about.name).ask_soon(Request::List).await;
            match answer.map(|answer| answer.head) {
                Ok(Reply::Volumes { records }) => records,
                _ => Vec::new(),
            }
        });
        let mut all: Vec<Record> = join_all(asks).await.into_iter().flatten().collect();
        all.sort_by(|one, two| (&one.name, &one.id).cmp(&(&two.name, &two.id)));
        all.dedup();
        all
    }

    pub(crate) fn reached(&self) -> impl Iterator<Item = &About> {
        std::iter::once(&self.me).chain(&self.others)
    }

    /// The volume called `name`, and the boxes that did not say if they have
    /// it. A copy that outlived its delete goes now, only where it was found.
    ///
    /// # Errors
    /// Two volumes have this name.
    pub async fn find(&self, name: &str) -> anyhow::Result<(Option<Record>, Vec<String>)> {
        ensure!(Record::valid_name(name), "{name:?} cannot name a volume");
        let asks = self.reached().map(|about| async {
            let state = self.state(&about.name, name).await;
            state
                .map(|state| Some((state?.record, about.name.clone())))
                .map_err(|_| about.name.clone())
        });
        let mut found: BTreeMap<Record, Vec<String>> = BTreeMap::new();
        let mut silent = self.away.clone();
        for answer in join_all(asks).await {
            match answer {
                Ok(Some((record, at))) => found.entry(record).or_default().push(at),
                Ok(None) => {}
                Err(name) => silent.push(name),
            }
        }
        let mut alive = Vec::new();
        for (record, told_by) in found {
            if self.was_deleted(&record).await {
                tracing::info!("{name}: clearing a copy of a deleted volume");
                self.drop_on(&record, &told_by).await;
            } else {
                alive.push(record);
            }
        }
        let one = alive.len() < 2;
        ensure!(one, Clash(format!("two volumes are called {name}")));
        Ok((alive.pop(), silent))
    }

    /// The copy of `name` the box `at` holds, if it holds one.
    pub(crate) async fn state(&self, at: &str, name: &str) -> anyhow::Result<Option<State>> {
        let find = Request::Find {
            name: name.to_string(),
        };
        match self.link(at).ask_soon(find).await?.head {
            Reply::Found { state } => {
                let sound = |state: &State| state.record.valid() && state.record.name == name;
                ensure!(state.iter().all(sound), "{at}: not a record of {name}");
                Ok(state)
            }
            other => bail!("{at}: {other:?}"),
        }
    }

    /// Whether most of a volume's boxes were told to delete it. A box that
    /// merely has no copy, such as one set up anew, proves nothing: the
    /// copy in hand may be the last one.
    pub(crate) async fn was_deleted(&self, record: &Record) -> bool {
        let asks = record.boxes.iter().map(|at| async {
            let id = record.id.clone();
            let answer = self.link(at).ask_soon(Request::Deleted { id }).await;
            matches!(answer.map(|answer| answer.head), Ok(Reply::Done { .. }))
        });
        let told = join_all(asks).await.into_iter().filter(|told| *told);
        told.count() >= record.majority()
    }
}
