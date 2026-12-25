//! LosOS Tag: the assistant people tag in LosOS Chat, and the queue,
//! visibility, bots and skills it is made of.
//!
//! A person tags it in a thread the way they tag `@losos-repos` today; it
//! answers in the thread with what the unified search over the box found
//! ([`Tag::search`]), and reads only the areas its clearance allows. It
//! runs like `@losos-repos` runs: lososd is an application service whose
//! namespace is every user on this box, so every assistant is a real
//! Matrix user (`@tag-<slug>:<server>`) lososd mints and posts as
//! ([`crate::chat::Chat::agent_message`]).
//!
//! The person shapes four things, all in `$LOSOS_TAG_FILE`
//! (`/var/lib/losos/tag.json`, written whole like `pictures.json`):
//!
//! * **visibility** ([`Visibility`]) — Git's three words, private then
//!   internal then public, shared with wikis and the SPA's field. A tag
//!   reads; it is never a publisher.
//! * **areas** ([`Area`]) — the mapping from a piece of the box's data to
//!   a visibility, by kind (`cloud`, `git`, `chat`, `mail`, `logs`). The
//!   more private the visibility, the tighter the clearance a bot or
//!   companion ([`Assistant::clearance`], `clearances`) needs to read it.
//! * **assistants** ([`Assistant`]) — user-defined tag agents, each with a
//!   persona prompt and a clearance, owned by the person who made it.
//!   Assistants take turns when a message names two of them, up to
//!   a few turns deep, so they talk to each other in the room.
//! * **skills** ([`Skill`]) — reusable instructions an ask names, the
//!   user-defined ones beside the box's own ([`Skill::predefined`]). A skill
//!   never widens an ask's clearance or tools.
//!
//! Two sources call the same gate ([`State::allowed`]): the tag's asks,
//! and each person's companion tool reads, which read at the clearance
//! the person set for themselves.
//!
//! # What the tag never does
//!
//! [`NoGo`] is the short list of verbs a tag never takes, whatever its
//! clearance and whatever a persona or a skill says: it never escalates
//! (`sudo`, a shell, a unit restart through anything but an explicit
//! tool), never buys, sells, rents or lends storage or compute (the
//! market's own words), and never touches the file
//! system of `notshared` — its home, its LosOS Cloud root on disk, its
//! app data. Not a prompt suggestion: [`NoGo::covering`] refuses the tool call and
//! the prompt carries it, so the model's own answer confirms it.
//!
//! # The queue
//!
//! A model turn takes minutes on two cores, so asks are jobs
//! ([`queue`]) that persist next to the rest of the file. Its shaping
//! rules are re-used from the T3 Code fork's background scheduler:
//!
//! * **Pressure pauses, never drops.** With less than a tenth
//!   of memory still available, work no person is waiting on
//!   ([`Origin::Suggestion`]) is *paused* and resumes on its own; an ask a
//!   person tagged in ([`Origin::Mention`]) is a person waiting, and runs
//!   regardless.
//! * **Idle holders are reaped under pressure first** ([`queue::reap_finished`]):
//!   a finished job waits [`queue::Sweep::Idle`] for its page, the sweep ages
//!   those out on the normal or the compressed threshold, and a holder
//!   with a running job is never reaped.
//! * The memory probe is 5 s cached ([`queue::MemProbe`]) so a sweep
//!   never hammers `/proc`.
//!
//! # The turn
//!
//! Every ask runs one loop ([`queue::turn`]) on the box's own model:
//! Ollama on loopback with the box's one model (`LOSOS_TAG_MODEL`, from
//! `losos.ai.model`), or an assistant's own. The search
//! ([`Tag::search`]) front-loads its hits into a turn's material, and the
//! model calls the box's tools (search, web search, browse, the granted
//! MCP servers) natively, a few rounds at most, before it answers.
//!
//! The rules themselves (all of the above that needs no file, socket or
//! clock) are in `backend/ai-core`, `losos_ai_core::tag`.

pub mod cache;
mod handoff;
pub mod mcps;
mod mesh;
mod model_choice;
mod post_json;
pub mod queue;
pub mod rooms;
pub mod store_mcps;
pub mod tools;
pub mod turn;
pub mod unsloth;

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;

use crate::textsearch::{CloudHit, GitHit};
use cache::Cache;
pub use losos_ai_core::tag::{
    heard, reader, Area, Assistant, Conversation, MatrixUser, NoGo, Reader, SearchHit, Skill,
    State, TagName, Visibility,
};
use losos_ai_core::tag::{Found, RepoHit};
use rooms::Rooms;

/// How the state file writes itself, beside `state.json` and
/// `pictures.json`.
const DEFAULT_FILE: &str = "/var/lib/losos/tag.json";

/// The tag's own state, file and mutex — [`crate::pictures`]'s shape.
pub struct Tag {
    inner: Mutex<State>,
    path: PathBuf,
    signals: Mutex<Option<Sender<queue::Signal>>>,
    /// What the assistants heard since their start, memory only.
    cache: Cache,
    rooms: Rooms,
}

impl Tag {
    /// What the rooms held, as text only, since the listener started.
    pub fn events(&self) -> &Cache {
        &self.cache
    }

    /// Who is in the assistants' rooms.
    pub fn rooms(&self) -> &Rooms {
        &self.rooms
    }

    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        let raw = std::fs::read_to_string(&path).ok();
        Tag {
            inner: Mutex::new(State::opened(raw.as_deref())),
            path,
            signals: Mutex::new(None),
            cache: Cache::default(),
            rooms: Rooms::default(),
        }
    }

    pub fn from_env() -> Self {
        Self::new(
            std::env::var_os("LOSOS_TAG_FILE")
                .map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from),
        )
    }

    pub fn state(&self) -> State {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Keep the file and the memory the same: write the file, and hand
    /// the same state back into the mutex.
    fn store(&self, state: State) {
        let raw = serde_json::to_string(&state).unwrap_or_else(|_| "{}".into());
        *self.inner.lock().unwrap_or_else(PoisonError::into_inner) = state;
        let tmp = self.path.with_extension("json.tmp");
        if let Err(e) = std::fs::write(&tmp, raw).and_then(|()| std::fs::rename(&tmp, &self.path)) {
            tracing::error!(error = ?e, path = %self.path.display(), "tag.json could not be written");
        }
    }

    /// Edit a copy of the state and keep it, unless the edit is refused.
    fn change<Kept>(
        &self,
        edit: impl FnOnce(&mut State) -> Result<Kept, String>,
    ) -> Result<Kept, String> {
        let mut state = self.state();
        let kept = edit(&mut state)?;
        self.store(state);
        Ok(kept)
    }

    /// What the SPA's Tag screen edits ([`State::view`]).
    pub fn view(&self, person: &str, admin: bool) -> Value {
        self.state().view(person, admin)
    }

    // ── Editing the four things, as the routes call them ──────────────────

    /// [`State::put_area`], kept.
    pub(crate) fn put_area(&self, who: &str, admin: bool, next: Area) -> Result<(), String> {
        self.change(|state| state.put_area(who, admin, next))
    }

    /// [`State::put_assistant`], kept.
    pub(crate) fn put_assistant(
        &self,
        who: &str,
        admin: bool,
        next: Assistant,
    ) -> Result<(), String> {
        self.change(|state| state.put_assistant(who, admin, next))
    }

    /// [`State::put_skill`], kept.
    pub(crate) fn put_skill(&self, who: &str, admin: bool, next: Skill) -> Result<(), String> {
        self.change(|state| state.put_skill(who, admin, next))
    }

    /// [`State::drop_skill`], kept.
    pub(crate) fn drop_skill(&self, who: &str, admin: bool, slug: &str) -> Result<(), String> {
        self.change(|state| state.drop_skill(who, admin, slug))
    }

    /// A person sets their own companion's clearance to one of the
    /// three visibilities.
    pub(crate) fn put_clearance(&self, who: &str, level: Visibility) {
        let mut state = self.state();
        state.put_clearance(who, level);
        self.store(state);
    }

    /// Change the file's jobs and write it; the queue runner's own move.
    pub fn update_jobs(&self, edit: impl FnOnce(&mut Vec<queue::Job>)) {
        let mut state = self.state();
        edit(&mut state.jobs);
        self.store(state);
    }

    /// Keep one finished ask as a conversation, newest first, capped.
    pub fn archive(&self, id: String, job: &queue::Job, answer: &str) {
        let mut state = self.state();
        state.archive(id, job, answer);
        self.store(state);
    }

    // ── The ask's own life, the queue's methods hang off this ─────────────

    /// Enqueue an ask, persisted with the rest; wakes the runner when one
    /// is going.
    pub(crate) fn enqueue(&self, job: queue::Job) -> Result<queue::Job, String> {
        let job = self.change(|state| state.enqueue(job, queue::Fresh::id))?;
        self.wake();
        Ok(job)
    }

    /// Stop one ask: the caller's own, an admin's anything.
    pub(crate) fn stop(&self, who: Option<&str>, admin: bool, id: &str) -> Result<(), String> {
        self.change(|state| state.stop(who, admin, id))
    }

    /// Tells the runner to look again after an edit, out of the enzyme's
    /// own side (the runner is spawned in `http`, this sends only).
    pub fn wake(&self) {
        if let Ok(signals) = self.signals.lock() {
            if let Some(sender) = signals.as_ref() {
                let _ = sender.send(queue::Signal::Work);
            }
        }
    }

    pub fn signals(&self) -> Receiver<queue::Signal> {
        let (sender, receiver) = channel();
        *self.signals.lock().unwrap_or_else(PoisonError::into_inner) = Some(sender);
        receiver
    }

    // ── The search the tag grounds its answers in ─────────────────────────

    /// One query, every source the caller reached, cut to what `reader`
    /// may read themselves and graded ([`State::search`]). `mail` and
    /// `chat` carry the hits a route had already fetched (the person's
    /// JMAP, the rooms' cache).
    pub fn search(
        &self,
        reader: &Reader,
        clearance: Visibility,
        cloud: &[CloudHit],
        git: &[GitHit],
        mail: Vec<(String, Vec<String>)>,
        chat: Vec<(String, Vec<String>)>,
    ) -> Vec<SearchHit> {
        let file = |hit: &CloudHit| (hit.path.clone(), hit.snippet.clone());
        let line = |hit: &GitHit| RepoHit {
            owner: hit.owner.clone(),
            repo: hit.repo.clone(),
            path: hit.path.clone(),
            snippet: hit.snippet.clone(),
        };
        let found = Found {
            files: cloud.iter().map(file).collect(),
            repos: git.iter().map(line).collect(),
            mail,
            rooms: chat,
        };
        self.state()
            .search(reader, clearance, found, crate::textsearch::MAX_HITS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_forgot_the_struture_comes_back_to_it() {
        let path = std::env::temp_dir().join("losos-tag-forget.json");
        std::fs::write(&path, b"{}").unwrap();
        let tag = Tag::new(path.clone());
        let state = tag.state();
        assert!(state.skills.iter().any(|s| s.slug == "find"));
        assert!(state.assistants.iter().any(|a| a.slug == "losos-tag"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_forgotten_builtin_comes_back_too() {
        let path = std::env::temp_dir().join("losos-tag-nobuiltin.json");
        std::fs::write(&path, br#"{"skills":[],"assistants":[]}"#).unwrap();
        let tag = Tag::new(path.clone());
        let state = tag.state();
        assert!(state.skills.iter().any(|s| s.slug == "find"));
        assert!(state.assistants.iter().any(|a| a.slug == "losos-tag"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn an_edit_is_in_the_file_and_a_refused_one_is_not() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tag.json");
        let tag = Tag::new(path.clone());
        tag.put_clearance("eva", Visibility::Private);
        let area = Area {
            kind: "photos".into(),
            owner: "eva".into(),
            reference: "x".into(),
            level: Visibility::Private,
        };
        assert!(tag.put_area("eva", true, area).is_err());
        assert_eq!(Tag::new(path).state(), tag.state());
        assert_eq!(tag.state().areas, [] as [Area; 0]);
    }

    #[test]
    fn the_searchs_own_hits_reach_the_rules() {
        let dir = tempfile::tempdir().unwrap();
        let tag = Tag::new(dir.path().join("tag.json"));
        let cloud = CloudHit {
            path: "garden/plan.md".into(),
            snippet: vec!["a".into()],
        };
        let git = GitHit {
            owner: "eva".into(),
            repo: "wallet".into(),
            branch: "main".into(),
            path: "spend.rs".into(),
            line: 1,
            snippet: vec!["b".into()],
        };
        let eva = Reader {
            name: "eva".into(),
            owner: true,
            ..Reader::default()
        };
        let hits = tag.search(&eva, Visibility::Internal, &[cloud], &[git], vec![], vec![]);
        let named = |hit: &SearchHit| (hit.path.clone(), hit.snippet.concat());
        let hits: Vec<(String, String)> = hits.iter().map(named).collect();
        assert_eq!(
            hits,
            [
                ("garden/plan.md".to_string(), "a".to_string()),
                ("eva/wallet:spend.rs".into(), "b".into()),
            ]
        );
    }
}
