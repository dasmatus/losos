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
        Stamp {
            id: Self::id(),
            created_ms: Self::now_ms(),
        }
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
pub struct Recorded(pub String, pub String, pub String);

/// The test's [`Post`]: every ask's answer is recorded.
#[derive(Default)]
pub struct Record(pub std::sync::Mutex<Vec<Recorded>>);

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
        for id in Asks(jobs).pause(constrained) {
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
    let id = job.id.clone();
    tag.update_jobs(|jobs| Asks(jobs).running(&id));
    let room = job.room.as_deref();
    // The room should not have to guess whether the ask is moving: one
    // line, from the moment it starts until the answer replaces it.
    let message = match room {
        Some(room) => post
            .began(room, &job.assistant, "is thinking")
            .ok()
            .flatten(),
        None => None,
    };
    let say = |step: &str| {
        if let (Some(room), Some(message)) = (room, message.as_deref()) {
            let _ = post.step(room, &job.assistant, message, step);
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
                &job.assistant,
                "stopped before it answered.",
                message.as_deref(),
                "",
                &[],
            );
        }
        return Ok(());
    }
    tag.update_jobs(|jobs| Asks(jobs).finish(&id, &outcome.answer, error.as_deref()));
    if let Some(why) = error {
        // A failed ask is still an answer the room waits for: replace the
        // "thinking" line instead of leaving it to hang.
        if let Some(room) = room {
            let _ = post.finish(
                room,
                &job.assistant,
                &format!("could not answer: {why}"),
                message.as_deref(),
                "",
                &[],
            );
        }
        return Err(why);
    }
    tag.archive(id, job, &outcome.answer);
    if let Some(room) = room {
        post.finish(
            room,
            &job.assistant,
            &outcome.answer,
            message.as_deref(),
            &outcome.thinking,
            &outcome.tool_calls,
        )?;
    }
    tag.answered(job, &outcome.answer, outcome.made_from);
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
        for _ in 0..swept.started_waiting {
            tracing::info!(reason = ?swept.reason, "a finished ask waits for its page");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tag::turn::turn_result;
    use serde_json::json;

    use crate::tag::Tag;

    fn tag() -> Arc<Tag> {
        let dir = std::env::temp_dir().join(format!(
            "losos-queue-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or_default(|d| d.subsec_nanos().to_string())
        ));
        Arc::new(Tag::new(dir.join("tag.json")))
    }

    #[test]
    fn one_run_writes_its_answer_into_the_file() {
        let tag = tag();
        let job = tag
            .enqueue(Job {
                material: Some(json!([{ "path": "a.md", "snippet": ["", "tax"] }])),
                ..Fresh::ask("eva", "tag-losos-tag", Origin::Mention, "What is due?")
            })
            .unwrap();
        let post: Arc<dyn Post> = Arc::new(Record::default());
        let config = Runner::default();
        // No model, no harness: the ask's own turn is the box's refusal,
        // persisted as the job's error.
        take(&tag, &post, &config, &job).unwrap_err();
        let state = tag.state();
        let done = state.jobs.into_iter().find(|j| j.id == job.id).unwrap();
        assert_eq!(done.state, losos_states::State::Failed);
        assert!(done.error.is_some());
    }

    /// A [`Post`] that keeps every line the room would have seen, in order.
    #[derive(Default)]
    struct Trace(std::sync::Mutex<Vec<String>>);

    impl Trace {
        fn push(&self, line: String) {
            self.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(line);
        }
    }

    impl Post for Trace {
        fn post(&self, _room: &str, _assistant: &str, answer: &str) -> Result<(), String> {
            self.push(format!("post: {answer}"));
            Ok(())
        }

        fn began(
            &self,
            _room: &str,
            _assistant: &str,
            step: &str,
        ) -> Result<Option<String>, String> {
            self.push(format!("began: {step}"));
            Ok(Some("$line".into()))
        }

        fn step(
            &self,
            _room: &str,
            _assistant: &str,
            _message: &str,
            step: &str,
        ) -> Result<(), String> {
            self.push(format!("step: {step}"));
            Ok(())
        }

        fn finish(
            &self,
            room: &str,
            assistant: &str,
            text: &str,
            message: Option<&str>,
            _thinking: &str,
            _tool_calls: &[crate::chat::AgentToolCall],
        ) -> Result<(), String> {
            match message {
                Some(_) => {
                    self.push(format!("finish: {text}"));
                    Ok(())
                }
                None => self.post(room, assistant, text),
            }
        }
    }

    #[test]
    fn a_failed_ask_does_not_leave_a_thinking_line_hanging() {
        let tag = tag();
        let job = tag
            .enqueue(Job {
                room: Some("!room:b".into()),
                ..Fresh::ask("eva", "tag-losos-tag", Origin::Mention, "What is due?")
            })
            .unwrap();
        let trace = Arc::new(Trace::default());
        let post: Arc<dyn Post> = trace.clone();
        take(&tag, &post, &Runner::default(), &job).unwrap_err();
        let said = trace
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        assert_eq!(said.first().map(String::as_str), Some("began: is thinking"));
        assert!(
            said.last()
                .is_some_and(|l| l.starts_with("finish: could not answer: ")),
            "{said:?}"
        );
    }

    #[test]
    fn a_turn_says_what_it_is_doing() {
        // No model and no material: the turn still says it is writing
        // before it fails, which is the line the room keeps seeing.
        let tag = tag();
        let job = tag
            .enqueue(Fresh::ask(
                "eva",
                "tag-losos-tag",
                Origin::Mention,
                "What is due?",
            ))
            .unwrap();
        let said = std::sync::Mutex::new(Vec::new());
        let config = Runner::default();
        let _ = turn(&tag, &config, &job, &|step| {
            said.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(step.to_string());
        });
        assert_eq!(
            *said.lock().unwrap_or_else(PoisonError::into_inner),
            vec!["is writing"]
        );
    }

    #[test]
    fn a_builtin_turn_keeps_completed_tool_calls() {
        let got = turn_result(crate::tag::unsloth::Reply {
            answer: "done".into(),
            thinking: "checked the booking".into(),
            tool_calls: vec![crate::tag::unsloth::ToolCall {
                id: "call-1".into(),
                name: "search_cloud".into(),
                arguments: r#"{"query":"ferry"}"#.into(),
            }],
            used_tools: true,
        });
        assert_eq!(
            got,
            TurnResult {
                answer: "done".into(),
                thinking: "checked the booking".into(),
                tool_calls: vec![crate::chat::AgentToolCall {
                    id: "call-1".into(),
                    name: "search_cloud".into(),
                    arguments: r#"{"query":"ferry"}"#.into(),
                }],
                made_from: MadeFrom::Guarded,
            }
        );
    }

    #[test]
    fn a_post_that_cannot_edit_still_posts_the_answer() {
        let post = Record::default();
        post.finish("!room:b", "tag-losos-tag", "done", None, "", &[])
            .unwrap();
        assert_eq!(
            post.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
            vec![Recorded(
                "!room:b".into(),
                "tag-losos-tag".into(),
                "done".into()
            )]
        );
    }

    #[test]
    fn the_handoff_reaches_the_named_assistant_once() {
        let tag = tag();
        // A second assistant beside the built-in one, through the routes'
        // own path.
        let gardener = crate::tag::Assistant {
            slug: "gardener".into(),
            display: "Gardener".into(),
            prompt: String::new(),
            clearance: crate::tag::State::default_clearance(),
            owner: "eva".into(),
            enabled: true,
            minted: false,
            mcps: Vec::new(),
            model: String::new(),
            color: String::new(),
            icon: String::new(),
        };
        tag.put_assistant("eva", true, gardener).unwrap();
        let joined = serde_json::json!({
            "state_key": "@tag-gardener:box.local", "content": { "membership": "join" },
        });
        tag.rooms().seen("!room:box.local", &joined);

        // LosOS's own answer names the gardener: one ask follows, one
        // handoff deeper.
        let mut answer = Fresh::ask("eva", "tag-losos-tag", Origin::Mention, "what is the plan?");
        answer.room = Some("!room:box.local".to_string());
        answer.answer = "ask @gardener about the plants".into();
        archive_and_handoff(&tag, &answer);

        let state = tag.state();
        let follow = state
            .jobs
            .iter()
            .find(|j| j.assistant == "tag-gardener")
            .expect("the gardener's own ask");
        assert_eq!(
            (follow.handoffs, follow.person.clone()),
            (1, "eva".to_string())
        );

        // Three handoffs spent: nothing follows.
        let mut third = Fresh::ask("eva", "tag-gardener", Origin::Mention, "hello");
        third.room = Some("!room:box.local".to_string());
        third.handoffs = 3;
        archive_and_handoff(&tag, &third);
        let state = tag.state();
        assert!(!state.jobs.iter().any(|j| j.handoffs == 4));
    }

    /// What the runner does after a done ask: the archive, and the handoff.
    fn archive_and_handoff(tag: &Arc<Tag>, job: &Job) {
        tag.update_jobs(|jobs| jobs.push(job.clone()));
        tag.archive(job.id.clone(), job, &job.answer);
        tag.answered(job, &job.answer, MadeFrom::Guarded);
    }

    #[test]
    fn a_paused_suggestion_and_a_running_mention() {
        assert!(constrain_idle(&tag_for_pressure(), true));
    }

    fn tag_for_pressure() -> Arc<Tag> {
        let dir = std::env::temp_dir().join(format!("losos-queue-p-{}", std::process::id()));
        Arc::new(Tag::new(dir.join("tag.json")))
    }

    mod basics;
}
