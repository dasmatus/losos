//! The ask queue: jobs, their runner, and the box's memory pressure.
//!
//! * **Pressure pauses, never drops**: when the host has less than a tenth
//!   of its memory available, background work ([`Origin::Suggestion`]) is
//!   paused, a state on the job restored once pressure passes.
//! * **A 5 s cached probe** ([`MemProbe`]) of `/proc/meminfo`; a read error
//!   answers "no pressure".
//! * **Finished asks age out sooner under pressure** ([`Finished`]), with the
//!   reason in the log; one with work in flight is never taken.
//!
//! The runner is one thread ([`run`]): it takes the first eligible job,
//! runs the turn on the box's own model ([`turn`]), posts the answer back
//! into the room as the assistant's Matrix user ([`Post`]) and hands a
//! reply's own `@name` on to the next assistant. The rules are
//! `losos_ai_core::tag`'s; the thread, the clock and the log are here.

use std::sync::{mpsc, Arc, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use losos_ai_core::tag::asks::Asks;
use losos_ai_core::tag::job::Stamp;
pub use losos_ai_core::tag::job::{Job, Origin};
use losos_ai_core::tag::pressure::Pressure;
pub use losos_ai_core::tag::pressure::Sweep;
pub use losos_ai_core::tag::prompts::MadeFrom;
pub use losos_ai_core::tag::reaper::Finished;
pub use losos_ai_core::tag::runner::Runner;

pub use super::tools::{tool_loop, Dispatch};
pub use super::turn::{turn, TurnResult};

/// What a new ask is told apart by, drawn here for the rules that take it.
pub(crate) struct Fresh;

impl Fresh {
    /// A fresh ask id, hex on 12 bytes of entropy.
    pub(crate) fn id() -> String {
        let mut bytes = [0u8; 12];
        rand::fill(&mut bytes[..]);
        Stamp::id_of(bytes)
    }

    /// Unix ms.
    pub(crate) fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
    }

    /// A new ask's id and time.
    pub(crate) fn stamp() -> Stamp {
        Stamp::new(Self::id(), Self::now_ms())
    }

    /// A new ask, taking its place now.
    pub(crate) fn ask(person: &str, assistant: &str, origin: Origin, question: &str) -> Job {
        Job::queued(Self::stamp(), person, assistant, origin, question)
    }
}

/// What wakes the runner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signal {
    /// An ask arrived or changed; look for work.
    Work,
    /// A job was cancelled by a page.
    Stopped,
}

/// The memory probe's own 5 s cache, one per runner.
pub struct MemProbe {
    inner: std::sync::Mutex<Option<(Instant, bool)>>,
}

impl MemProbe {
    pub(crate) fn new() -> Self {
        MemProbe {
            inner: std::sync::Mutex::new(None),
        }
    }

    /// True while the box has less than a tenth of its memory
    /// available. Deliberately low: this gates background work and
    /// compresses the reaper's sweep, not a person's waiting turn.
    pub fn constrained(&self) -> bool {
        match self.inner.lock() {
            Ok(mut slot) => {
                if let Some((at, answer)) = *slot {
                    if at.elapsed() < Duration::from_secs(5) {
                        return answer;
                    }
                }
                let answer = memory_pressure();
                *slot = Some((Instant::now(), answer));
                answer
            }
            Err(_) => false,
        }
    }
}

impl Default for MemProbe {
    fn default() -> Self {
        Self::new()
    }
}

/// One `/proc/meminfo` read. A read error answers "no pressure": the
/// probe is optional and its absence must never fail a sweep hard.
pub(crate) fn memory_pressure() -> bool {
    std::fs::read_to_string("/proc/meminfo").is_ok_and(|raw| Pressure::in_meminfo(&raw))
}

/// How an ask reaches the room it came from: the chat's own send, as the
/// assistant's Matrix user, or the test's capture.
///
/// The answer is not the only thing the room sees: an ask that takes a
/// while posts one line when it starts, rewrites it as the turn moves on
/// and leaves the answer in its place. Backends that cannot edit a message
/// post the answer alone.
pub trait Post: Send + Sync {
    /// # Errors
    /// The reason, when the message cannot be sent.
    fn post(&self, room: &str, assistant_localpart: &str, answer: &str) -> Result<(), String>;

    /// Post the opening line ("… is thinking") and return its event id,
    /// when the backend can edit it later.
    /// # Errors
    /// The reason, when the line cannot be posted.
    fn began(
        &self,
        _room: &str,
        _assistant_localpart: &str,
        _step: &str,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }

    /// Rewrite the message `message` as the turn reaches a new step.
    /// # Errors
    /// The reason, when the message cannot be edited.
    fn step(
        &self,
        _room: &str,
        _assistant_localpart: &str,
        _message: &str,
        _step: &str,
    ) -> Result<(), String> {
        Ok(())
    }

    /// Put the final text (the answer, or a line saying what went wrong)
    /// where the opening line was, or post it afresh: a "thinking" line
    /// must never be the last thing a room hears.
    /// # Errors
    /// The reason, when the text cannot be posted.
    fn finish(
        &self,
        room: &str,
        assistant_localpart: &str,
        text: &str,
        _message: Option<&str>,
        _thinking: &str,
        _tool_calls: &[crate::chat::AgentToolCall],
    ) -> Result<(), String> {
        self.post(room, assistant_localpart, text)
    }
}

/// One post a test kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded(String, String, String);

/// The test's [`Post`]: every ask's answer is recorded.
#[derive(Default)]
pub struct Record(std::sync::Mutex<Vec<Recorded>>);

impl Post for Record {
    fn post(&self, room: &str, assistant_localpart: &str, answer: &str) -> Result<(), String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Recorded(
                room.into(),
                assistant_localpart.into(),
                answer.into(),
            ));
        Ok(())
    }
}

/// Run the queue until the process ends: one job at a time, the sweeps in
/// between. Spawned once, by `http`'s serve, next to the git rooms'
/// listener.
pub fn run(
    tag: &Arc<crate::tag::Tag>,
    post: &Arc<dyn Post>,
    config: &Runner,
    wake: &mpsc::Receiver<Signal>,
) {
    let probe = MemProbe::new();
    let started = Instant::now();
    let mut done = Finished::default();
    loop {
        // Whether anything wakes us sooner than the sweep would.
        let signal = wake.recv_timeout(Sweep::Every.time()).ok();
        let constrained = probe.constrained();
        if let Some(Signal::Stopped) = signal {
            // A page stopped an ask: its holder dies at once.
            reap_finished(tag, constrained, &mut done, started.elapsed());
            continue;
        }
        if constrain_idle(tag, constrained) {
            // Fresh pressure: the background jobs pause on the spot.
            reap_finished(tag, constrained, &mut done, started.elapsed());
            continue;
        }
        let next = tag.state().next_ask(constrained).cloned();
        if let Some(job) = next {
            if let Err(why) = take(tag, post, config, &job) {
                tracing::warn!(error = ?why, "a tag ask failed: {}", why);
            }
        }
        reap_finished(tag, constrained, &mut done, started.elapsed());
    }
}

/// Pause (or resume) the ask that is not a person's waiting.
fn constrain_idle(tag: &Arc<crate::tag::Tag>, constrained: bool) -> bool {
    let why = if constrained {
        "background work paused"
    } else {
        "background work resumed"
    };
    tag.update_jobs(|jobs| {
        for id in Asks::new(jobs).pause(constrained) {
            tracing::info!(%id, "{why}");
        }
    });
    constrained
}

/// Run one ask, blocking, and put its answer where it belongs.
pub(crate) fn take(
    tag: &Arc<crate::tag::Tag>,
    post: &Arc<dyn Post>,
    config: &Runner,
    job: &Job,
) -> Result<(), String> {
    let id = job.id().clone();
    tag.update_jobs(|jobs| Asks::new(jobs).running(&id));
    let room = job.room().as_deref();
    // The room should not have to guess whether the ask is moving: one
    // line, from the moment it starts until the answer replaces it.
    let message = match room {
        Some(room) => post
            .began(room, job.assistant(), "is thinking")
            .ok()
            .flatten(),
        None => None,
    };
    let say = |step: &str| {
        if let (Some(room), Some(message)) = (room, message.as_deref()) {
            let _ = post.step(room, job.assistant(), message, step);
        }
    };
    let answer = turn(tag, config, job, &say);
    let (outcome, error) = match answer {
        Ok(outcome) => (outcome, None),
        Err(why) => (TurnResult::default(), Some(why)),
    };
    if tag.state().is_stopped(&id) {
        // The page stopped this ask; say so where the line already is.
        if let Some(room) = room {
            let _ = post.finish(
                room,
                job.assistant(),
                "stopped before it answered.",
                message.as_deref(),
                "",
                &[],
            );
        }
        return Ok(());
    }
    tag.update_jobs(|jobs| Asks::new(jobs).finish(&id, outcome.answer(), error.as_deref()));
    if let Some(why) = error {
        // A failed ask is still an answer the room waits for: replace the
        // "thinking" line instead of leaving it to hang.
        if let Some(room) = room {
            let _ = post.finish(
                room,
                job.assistant(),
                &format!("could not answer: {why}"),
                message.as_deref(),
                "",
                &[],
            );
        }
        return Err(why);
    }
    tag.archive(id, job, outcome.answer());
    if let Some(room) = room {
        post.finish(
            room,
            job.assistant(),
            &outcome.posted(),
            message.as_deref(),
            outcome.thinking(),
            outcome.tool_calls(),
        )?;
    }
    tag.answered(job, outcome.answer(), outcome.made_from());
    Ok(())
}

/// Age out the finished jobs, with the threshold's reason in the log. `now`
/// is the time since the runner started.
pub fn reap_finished(
    tag: &Arc<crate::tag::Tag>,
    constrained: bool,
    done: &mut Finished,
    now: Duration,
) {
    tag.update_jobs(|jobs| {
        let swept = done.sweep(jobs, now, constrained);
        for _ in 0..swept.started_waiting() {
            tracing::info!(reason = ?swept.reason(), "a finished ask waits for its page");
        }
    });
}

#[cfg(test)]
mod tests;
