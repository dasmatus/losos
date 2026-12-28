//! What is remembered about a job, and what to do about it next.

use alloc::string::String;
use serde::{Deserialize, Serialize};

use crate::{Ask, Seen, State};

/// How a job ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Done,
    Failed,
    Interrupted,
    /// Its owner stopped it.
    Stopped,
    /// It reached its time limit.
    TimedOut,
    /// No box took it in time.
    Expired,
}

/// What the one who runs the job has to do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// Nothing; look again later.
    Wait,
    /// Keep the logs, remove the service and settle the hours.
    End(Outcome),
}

/// The limit on waiting for a box.
enum Patience {
    Queued,
}

impl Patience {
    fn seconds(&self) -> u64 {
        match self {
            Self::Queued => 24 * 3600,
        }
    }
}

/// A job from its start to after its end. All times are Unix seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(id, owner, node, ask, created_at, started_at, ended_at, exit_code, why),
    copy(outcome)
)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    id: String,
    /// Who asked for it: a tenant on an edge, a person on a box.
    owner: String,
    /// The box it runs on.
    node: String,
    ask: Ask,
    created_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    started_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ended_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    outcome: Option<Outcome>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exit_code: Option<i64>,
    /// Why it waits or did not start, in Docker's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    why: Option<String>,
}

impl Record {
    #[must_use]
    pub fn new(id: String, owner: String, node: String, ask: Ask, now: u64) -> Self {
        Self {
            id,
            owner,
            node,
            ask,
            created_at: now,
            started_at: None,
            ended_at: None,
            outcome: None,
            exit_code: None,
            why: None,
        }
    }

    /// The word a page shows for it.
    #[must_use]
    pub fn state(&self) -> State {
        match self.outcome {
            Some(Outcome::Done) => State::Done,
            Some(Outcome::Failed) => State::Failed,
            Some(_) => State::Interrupted,
            None if self.started_at.is_some() => State::Running,
            None => State::Queued,
        }
    }

    /// Take in one look at the Swarm and say what to do. The time limit
    /// counts from the first look that saw it run.
    pub fn look(&mut self, seen: &Seen, now: u64) -> Next {
        if self.outcome.is_some() {
            return Next::Wait;
        }
        self.why.clone_from(seen.why());
        let ran = seen.state() == State::Running || seen.exit_code().is_some();
        if ran && self.started_at.is_none() {
            self.started_at = Some(now);
        }
        match seen.state() {
            State::Done => Next::End(self.end(Outcome::Done, seen.exit_code(), now)),
            State::Failed => Next::End(self.end(Outcome::Failed, seen.exit_code(), now)),
            State::Interrupted => Next::End(self.end(Outcome::Interrupted, seen.exit_code(), now)),
            State::Queued | State::Running => match self.overdue(now) {
                Some(outcome) => Next::End(self.end(outcome, None, now)),
                None => Next::Wait,
            },
        }
    }

    /// Its owner stops it. `false` when it had ended already.
    pub fn stop(&mut self, now: u64) -> bool {
        if self.outcome.is_some() {
            return false;
        }
        self.end(Outcome::Stopped, None, now);
        true
    }

    /// The whole vCPU-hours it is charged: none when it never ran, rounded
    /// down when the Swarm cut it short, and rounded up otherwise.
    #[must_use]
    pub fn used_vcpu_hours(&self, now: u64) -> u64 {
        let Some(started) = self.started_at else {
            return 0;
        };
        let ran = self.ended_at.unwrap_or(now).saturating_sub(started);
        let ran = ran.clamp(1, u64::from(self.ask.max_seconds()).max(1));
        if self.outcome == Some(Outcome::Interrupted) {
            return u64::from(self.ask.vcpu()) * ran / 3600;
        }
        self.ask.vcpu_hours(ran)
    }

    /// Whether its whole limit has gone by since its start, or since it was
    /// asked for when no start could be written down. Ask before a look,
    /// which sets one.
    #[must_use]
    pub fn past_limit(&self, now: u64) -> bool {
        let from = self.started_at.unwrap_or(self.created_at);
        now >= from + u64::from(self.ask.max_seconds())
    }

    fn overdue(&self, now: u64) -> Option<Outcome> {
        match self.started_at {
            Some(started) if now >= started + u64::from(self.ask.max_seconds()) => {
                Some(Outcome::TimedOut)
            }
            None if now >= self.created_at + Patience::Queued.seconds() => Some(Outcome::Expired),
            _ => None,
        }
    }

    fn end(&mut self, outcome: Outcome, exit_code: Option<i64>, now: u64) -> Outcome {
        self.outcome = Some(outcome);
        self.exit_code = exit_code;
        self.ended_at = Some(now);
        outcome
    }
}
