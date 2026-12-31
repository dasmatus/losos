//! The mesh's storage as one picture: what each box adds, how much more
//! fits, and every volume on it.

use alloc::string::{String, ToString as _};
use alloc::vec::Vec;
use core::time::Duration;

use futures_util::{stream, StreamExt as _};
use serde::Serialize;

use crate::clock::Clock as _;
use crate::kept::{Health, Kept};
use crate::link::Link;
use crate::placing::{Places, Reach};
use crate::room::Room;
use crate::state::About;

/// One box's part of the storage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(name, on))]
pub struct Part {
    name: String,
    on: bool,
    shares: bool,
    /// Free bytes it offers for copies.
    free: u64,
    /// Bytes the copies on it take.
    used: u64,
    /// An edge gateway listed it, and it was not paired by a code.
    pooled: bool,
}

/// The whole picture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(total, free, used, room, boxes, volumes),
    copy(state),
    take(volumes)
)]
#[serde(rename_all = "camelCase")]
pub struct Survey {
    on: bool,
    state: Health,
    this_box: String,
    total: u64,
    free: u64,
    used: u64,
    /// How many copies `room` counts with.
    copies: usize,
    /// How much new data fits in that many copies.
    room: u64,
    boxes: Vec<Part>,
    volumes: Vec<Kept>,
}

impl Part {
    fn of(about: &About) -> Self {
        Self {
            name: about.name().clone(),
            on: true,
            shares: about.shares(),
            free: if about.shares() { about.free() } else { 0 },
            used: about.used(),
            pooled: false,
        }
    }

    fn away(name: &str) -> Self {
        Self {
            name: name.to_string(),
            on: false,
            shares: false,
            free: 0,
            used: 0,
            pooled: false,
        }
    }

    fn beside(self, me: &About) -> Self {
        let pooled = self.name != *me.name() && !me.peers().contains(&self.name);
        Self { pooled, ..self }
    }
}

impl<Way: Reach> Places<Way> {
    /// The mesh's storage as this box and its paired boxes tell it now.
    pub async fn survey(&self) -> Survey {
        let before = self.hear().await;
        let now = if before.is_settled() {
            before.clone()
        } else {
            <Way::Port as Link>::Clock::rest(Duration::from_secs(1)).await;
            self.hear().await
        };
        let earlier = before.volumes();
        let there = now.volumes().iter().map(|(record, held)| async move {
            // A box that answers without its copy: the volume may be deleted.
            let lacks = |name: &String| {
                !held.copies().contains_key(name)
                    && !held.unread().contains(name)
                    && !self.away().contains(name)
            };
            if record.boxes().iter().any(lacks) && self.was_deleted(record).await {
                return None;
            }
            let before = earlier.get(record).unwrap_or(held);
            Some(Kept::read(record, before.copies(), held.copies()))
        });
        let there = stream::iter(there).buffer_unordered(16);
        let mut volumes: Vec<Kept> = there.filter_map(core::future::ready).collect().await;
        volumes.sort_by(|one, two| (one.account(), one.name()).cmp(&(two.account(), two.name())));

        let room = Room::together(self.me(), self.others().iter());
        let mut boxes: Vec<Part> = self.reached().map(Part::of).collect();
        boxes.extend(self.away().iter().map(|name| Part::away(name)));
        let mut boxes: Vec<Part> = boxes
            .into_iter()
            .map(|part| part.beside(self.me()))
            .collect();
        boxes.sort_by(|one, two| one.name.cmp(&two.name));
        let mut survey = Survey::sum(self.me().name(), &room, boxes, volumes);
        if now.partial() {
            survey.state = survey.state.max(Health::Degraded);
        }
        survey
    }
}

impl Survey {
    fn sum(me: &str, room: &Room, boxes: Vec<Part>, volumes: Vec<Kept>) -> Self {
        // Three copies unless asked otherwise, and fewer on fewer boxes. One
        // that is off still counts: without it, new data has to wait.
        let away = boxes.iter().filter(|part| !part.on).count();
        let copies = (room.words().len() + away).min(3);
        // The other boxes choose these numbers, so a sum may not wrap.
        let free = boxes
            .iter()
            .fold(0, |sum: u64, part| sum.saturating_add(part.free));
        let used = boxes
            .iter()
            .fold(0, |sum: u64, part| sum.saturating_add(part.used));
        let mut state = if boxes.iter().all(|part| part.on) {
            Health::Ready
        } else {
            Health::Degraded
        };
        for volume in &volumes {
            state = state.max(volume.state());
        }
        Self {
            on: true,
            state,
            this_box: me.to_string(),
            total: free.saturating_add(used),
            free,
            used,
            copies,
            room: room.for_copies(copies),
            boxes,
            volumes,
        }
    }
}
