//! What the boxes in reach say of every volume they hold a copy of.

use std::collections::{BTreeMap, BTreeSet};

use futures_util::future::join_all;

use crate::link::Link as _;
use crate::message::{Reply, Request};
use crate::placing::Places;
use crate::record::Record;
use crate::state::State;

/// One volume's copies, by box.
#[derive(Debug, Clone)]
pub(crate) struct Held {
    pub(crate) record: Record,
    pub(crate) copies: BTreeMap<String, State>,
    /// Boxes that have a copy and could not read it out.
    pub(crate) unread: BTreeSet<String>,
}

/// Every volume the boxes told of, by id.
#[derive(Debug, Clone, Default)]
pub(crate) struct Heard {
    pub(crate) volumes: BTreeMap<String, Held>,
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

impl Places {
    /// Ask every box in reach for its volumes, then each volume's boxes for
    /// their copies. A damaged copy keeps its box from listing any volume,
    /// so the names come from whichever box has them.
    pub(crate) async fn hear(&self) -> Heard {
        let lists = self.reached().map(|about| async {
            let answer = self.link(&about.name).ask_soon(Request::List).await;
            match answer.map(|answer| answer.head) {
                Ok(Reply::Volumes { records }) => Some(records),
                _ => None,
            }
        });
        let lists = join_all(lists).await;
        let partial = lists.iter().any(Option::is_none);
        let listed = lists.into_iter().flatten().flatten();
        let records: BTreeMap<String, Record> =
            listed.map(|record| (record.id.clone(), record)).collect();
        let volumes = records.into_iter().map(|(id, record)| async {
            let held = self.copies_of(record).await;
            (id, held)
        });
        Heard {
            volumes: join_all(volumes).await.into_iter().collect(),
            partial,
        }
    }

    async fn copies_of(&self, record: Record) -> Held {
        let on = |name: &&String| self.reached().any(|about| about.name == **name);
        let asks = record.boxes.iter().filter(on).map(|name| async {
            let copy = self.state(name, &record.name).await;
            (name.clone(), copy)
        });
        let (mut copies, mut unread) = (BTreeMap::new(), BTreeSet::new());
        for (name, copy) in join_all(asks).await {
            match copy {
                Ok(Some(copy)) if copy.record.id == record.id => {
                    copies.insert(name, copy);
                }
                Ok(_) => {}
                Err(_) => {
                    unread.insert(name);
                }
            }
        }
        Held {
            record,
            copies,
            unread,
        }
    }
}
