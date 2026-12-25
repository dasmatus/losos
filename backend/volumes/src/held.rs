//! What the boxes in reach say of every volume they hold a copy of.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};

use futures_util::future::join_all;
use futures_util::{stream, StreamExt as _};
use tokio::time::error::Elapsed;

use crate::link::Link as _;
use crate::message::{Reply, Request};
use crate::placing::Places;
use crate::record::Record;
use crate::state::State;

/// One volume's copies, by box.
#[derive(Debug, Clone)]
pub(crate) struct Held {
    pub(crate) copies: BTreeMap<String, State>,
    /// Boxes that have a copy and could not read it out.
    pub(crate) unread: BTreeSet<String>,
}

/// Every volume the boxes told of.
#[derive(Debug, Clone, Default)]
pub(crate) struct Heard {
    pub(crate) volumes: BTreeMap<Record, Held>,
    /// Whether a box could not list its volumes, so one may be missing.
    pub(crate) partial: bool,
}

impl Heard {
    /// Whether one reading is enough: all was read, and the copies of each
    /// volume stand at one version.
    pub(crate) fn is_settled(&self) -> bool {
        !self.partial && self.volumes.values().all(Held::is_level)
    }
}

impl Held {
    fn is_level(&self) -> bool {
        let mut versions = self.copies.values().map(|copy| copy.version);
        let first = versions.next();
        self.unread.is_empty() && versions.all(|version| Some(version) == first)
    }
}

/// Boxes that let a question run out. One pass asks them no more: each
/// question would cost the same wait again.
#[derive(Default)]
struct Silent(Mutex<BTreeSet<String>>);

impl Silent {
    fn note<Answer>(&self, name: &str, answer: anyhow::Result<Answer>) -> Result<Answer, ()> {
        answer.map_err(|error| {
            if error.is::<Elapsed>() {
                let mut names = self.0.lock().unwrap_or_else(PoisonError::into_inner);
                names.insert(name.to_string());
            }
        })
    }

    fn has(&self, name: &str) -> bool {
        let names = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        names.contains(name)
    }
}

impl Places {
    /// Ask every box in reach for its volumes, then each volume's boxes for
    /// their copies. A damaged copy keeps its box from listing any volume,
    /// so the names come from whichever box has them. A paired box speaks
    /// only for volumes it has a copy of; this one's are all told.
    pub(crate) async fn hear(&self) -> Heard {
        let silent = Silent::default();
        let silent = &silent;
        let lists = self.reached().map(|about| async {
            let mine = about.name == self.me.name;
            let answer = self.link(&about.name).ask_soon(Request::List).await;
            match silent.note(&about.name, answer).map(|answer| answer.head) {
                Ok(Reply::Volumes { mut records }) => {
                    let theirs = |record: &Record| {
                        record.boxes.contains(&about.name) && self.can_judge(record)
                    };
                    records.retain(|record| record.valid() && (mine || theirs(record)));
                    Some(records)
                }
                _ => None,
            }
        });
        let lists = join_all(lists).await;
        let partial = lists.iter().any(Option::is_none);
        let listed = lists.into_iter().flatten().flatten();
        let records: BTreeSet<Record> = listed.collect();
        let volumes = records.into_iter().map(|record| async move {
            let held = self.copies_of(&record, silent).await;
            (record, held)
        });
        // A few at a time: each question is a connection of hivemind's.
        let volumes = stream::iter(volumes).buffer_unordered(16);
        Heard {
            volumes: volumes.collect().await,
            partial,
        }
    }

    /// Whether this box can tell how a volume is doing: it has a copy, or it
    /// is paired with every box that has one. From anywhere else a copy that
    /// is fine looks like one that is lost.
    fn can_judge(&self, record: &Record) -> bool {
        let known = |name: &String| {
            self.away.contains(name) || self.reached().any(|about| about.name == *name)
        };
        record.boxes.contains(&self.me.name) || record.boxes.iter().all(known)
    }

    async fn copies_of(&self, record: &Record, silent: &Silent) -> Held {
        let on = |name: &&String| self.reached().any(|about| about.name == **name);
        let asks = record.boxes.iter().filter(on).map(|name| async {
            if silent.has(name) {
                return (name.clone(), Err(()));
            }
            let copy = self.state(name, &record.name).await;
            (name.clone(), silent.note(name, copy))
        });
        let (mut copies, mut unread) = (BTreeMap::new(), BTreeSet::new());
        for (name, copy) in join_all(asks).await {
            match copy {
                Ok(Some(copy)) if copy.record == *record => {
                    copies.insert(name, copy);
                }
                Ok(_) => {}
                Err(()) => {
                    unread.insert(name);
                }
            }
        }
        Held { copies, unread }
    }
}
