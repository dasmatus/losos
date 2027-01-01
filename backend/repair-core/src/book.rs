//! What was tried, what is resting, and how much the box still allows
//! itself. Kept in one file, so a restart forgets no limit.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{Attempt, Kind, Rests, Service};

/// The box's own allowance, below what the models allow.
#[repr(u64)]
#[derive(Debug, Clone, Copy)]
enum Allowed {
    /// Attempts at one service a day.
    PerService = 3,
    /// Questions to any model a day.
    AsksADay = 20,
    /// Seconds in that day.
    Day = 24 * 60 * 60,
    /// Seconds before the box asks again what had no answer.
    Again = 60 * 60,
    /// Attempts the pages can look back on.
    Kept = 100,
}

/// Why nothing may be asked now, and the unix time it may be again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// This service had its attempts for the day.
    Service(u64),
    /// The box had its questions for the day.
    Box(u64),
    /// Every model is at its limit.
    Models(u64),
}

impl Pause {
    #[must_use]
    pub fn until(self) -> u64 {
        match self {
            Self::Service(until) | Self::Box(until) | Self::Models(until) => until,
        }
    }

    /// The word the pages translate.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Service(_) => "serviceLimit",
            Self::Box(_) => "boxLimit",
            Self::Models(_) => "modelLimit",
        }
    }

    #[must_use]
    pub fn view(self) -> Value {
        json!({ "code": self.code(), "until": self.until() })
    }
}

/// Everything about repairs that is written down.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(attempts, rests, lang), edit(rests), set(lang))]
#[serde(default)]
pub struct Book {
    /// The newest last.
    attempts: Vec<Attempt>,
    /// When a model was asked, in unix seconds.
    asks: Vec<u64>,
    rests: Rests,
    /// The language of whoever last asked for a repair, as its code.
    lang: String,
}

impl Book {
    /// Write a new attempt down.
    pub fn begin(&mut self, attempt: Attempt) {
        self.attempts.push(attempt);
        let extra = self.attempts.len().saturating_sub(Allowed::Kept as usize);
        self.attempts.drain(..extra);
    }

    /// The attempt that is on, or was last.
    pub fn latest_mut(&mut self) -> Option<&mut Attempt> {
        self.attempts.last_mut()
    }

    /// The last attempt at one service.
    #[must_use]
    pub fn last(&self, kind: Kind, id: &str) -> Option<&Attempt> {
        self.attempts.iter().rev().find(|one| one.is_of(kind, id))
    }

    /// A model is about to be asked.
    pub fn asked(&mut self, now: u64) {
        self.asks
            .retain(|at| at.saturating_add(Allowed::Day as u64) > now);
        self.asks.push(now);
    }

    /// Questions left today.
    #[must_use]
    pub fn asks_left(&self, now: u64) -> u64 {
        (Allowed::AsksADay as u64).saturating_sub(Self::recent(&self.asks, now).len() as u64)
    }

    /// What keeps any service from an attempt now.
    #[must_use]
    pub fn paused(&self, now: u64) -> Option<Pause> {
        Self::over(&self.asks, now, Allowed::AsksADay)
            .map(Pause::Box)
            .or_else(|| self.rests.first_back(now).map(Pause::Models))
    }

    /// What keeps this service from an attempt now. An attempt that asked no
    /// model does not count.
    #[must_use]
    pub fn paused_for(&self, kind: Kind, id: &str, now: u64) -> Option<Pause> {
        let tries: Vec<u64> = self
            .attempts
            .iter()
            .filter(|one| one.is_of(kind, id) && one.asked())
            .map(Attempt::at)
            .collect();
        Self::over(&tries, now, Allowed::PerService)
            .map(Pause::Service)
            .or_else(|| self.paused(now))
    }

    /// Whether the box may try this service by itself: never the same
    /// settings twice, unless the last attempt ended for want of an answer.
    #[must_use]
    pub fn is_due(&self, service: &Service, now: u64) -> bool {
        let (kind, id) = (service.kind(), service.id());
        let is_new = self.last(kind, id).is_none_or(|last| {
            let is_later = last.at().saturating_add(Allowed::Again as u64) <= now;
            last.mark() != service.mark() || (last.may_pass() && is_later)
        });
        let is_next = self.last(kind, id).is_some_and(Attempt::is_for_models);
        (is_new && self.may_look(service, now))
            || ((is_new || is_next) && self.paused_for(kind, id, now).is_none())
    }

    /// Whether the project's own file may be looked for. That asks no model,
    /// so no limit holds it back but this: once a day for the same settings.
    #[must_use]
    pub fn may_look(&self, service: &Service, now: u64) -> bool {
        !self.attempts.iter().any(|one| {
            one.looked()
                && one.is_of(service.kind(), service.id())
                && one.mark() == service.mark()
                && one.at().saturating_add(Allowed::Day as u64) > now
        })
    }

    fn recent(times: &[u64], now: u64) -> Vec<u64> {
        let day = Allowed::Day as u64;
        times
            .iter()
            .copied()
            .filter(|at| at.saturating_add(day) > now)
            .collect()
    }

    /// When one more fits, if `most` are used up.
    fn over(times: &[u64], now: u64, most: Allowed) -> Option<u64> {
        let recent = Self::recent(times, now);
        let extra = recent.len().checked_sub(most as usize)?;
        recent
            .get(extra)
            .map(|at| at.saturating_add(Allowed::Day as u64))
    }
}
