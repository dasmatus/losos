//! Moderation: reports, mutes, suspensions and the log of what moderators
//! did, in one place for every app on the box.
//!
//! - A report (`POST /api/reports`) names an app, a reference inside it
//!   (a mail's id, a chat event's id, a profile's picture) and a reason.
//!   It never carries the thing itself: the queue shows who reported what
//!   and why, not the picture or the message. A report of a child being
//!   harmed keeps not even the reporter's note, and the only thing a
//!   moderator can do with it is hide it without opening it.
//! - A mute stops a person speaking: the routes `sections.json`'s `speech`
//!   lists answer 403 until it ends.
//! - A suspension disables the account in the people file, which LosOS
//!   Login reads on every request, until it ends; [`Moderation::lift_due`]
//!   enables it again, from a timer, because a suspended person never
//!   reaches this daemon to trigger it.
//! - Mail a moderator held stays in the recipient's Quarantine folder, out
//!   of the folder list, and does not open until it is let go.
//!
//! The rules are `losos_chat_core::moderation`; here are the files. Everything
//! is one JSON document, `/var/lib/losos/moderation.json`, and every action is
//! a line of `/var/lib/losos/moderation.log`.

use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub use losos_chat_core::moderation::{
    Act, App, Entry, Hold, Holds, Limit, NewReport, Reason, Refused, Report, State,
};
use losos_chat_core::moderation::{Document, Filed};

/// Write `bytes` to `path` through a temporary file and a rename.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let dir = path.parent().unwrap_or(Path::new("/"));
    std::fs::create_dir_all(dir)?;
    let name = path
        .file_name()
        .map_or_default(|n| n.to_string_lossy().into_owned());
    let tmp = dir.join(format!(".{name}.tmp"));
    {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(bytes)?;
        f.write_all(b"\n")?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub struct Moderation {
    path: PathBuf,
    log: PathBuf,
    lock: Mutex<()>,
}

impl Moderation {
    pub fn new(path: impl Into<PathBuf>, log: impl Into<PathBuf>) -> Moderation {
        Moderation {
            path: path.into(),
            log: log.into(),
            lock: Mutex::new(()),
        }
    }

    pub(crate) fn from_env() -> Moderation {
        let env = |name: &str, default: &str| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map_or_else(|| PathBuf::from(default), PathBuf::from)
        };
        Moderation::new(
            env("LOSOS_MODERATION_FILE", "/var/lib/losos/moderation.json"),
            env("LOSOS_MODERATION_LOG", "/var/lib/losos/moderation.log"),
        )
    }

    fn read(&self) -> anyhow::Result<Document> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| anyhow::anyhow!("reading {}: {e}", self.path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Document::default()),
            Err(e) => Err(anyhow::anyhow!("reading {}: {e}", self.path.display())),
        }
    }

    fn write(&self, doc: &Document) -> anyhow::Result<()> {
        write_atomic(&self.path, &serde_json::to_vec_pretty(doc)?)
    }

    /// Held from reading the document to writing it back.
    fn guard(&self) -> MutexGuard<'_, ()> {
        self.lock.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Add a line to the log. A log that cannot be written is said in the
    /// daemon's own log; the action it describes has happened.
    pub fn note(&self, at: u64, by: &str, action: &str, about: Option<&str>, detail: &str) {
        let line = Entry::new(at, by, action, about, detail).line();
        let done = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(&self.log)
            .and_then(|mut f| writeln!(f, "{line}"));
        if let Err(e) = done {
            tracing::error!(error = ?e, path = %self.log.display(), "moderation log write failed");
        }
    }

    /// The newest `count` lines of the log, newest first.
    pub fn log(&self, count: usize) -> Vec<Entry> {
        let text = std::fs::read_to_string(&self.log).unwrap_or_default();
        Entry::newest(&text, count)
    }

    /// File a report. Returns its id.
    pub(crate) fn report(&self, by: &str, new: NewReport, now: u64) -> anyhow::Result<String> {
        let guard = self.guard();
        let mut doc = self.read()?;
        let about = new.about.clone();
        let (id, words) = match doc.file(by, new, now)? {
            Filed::New { id, words } => (id, words),
            Filed::Repeat(id) => return Ok(id),
        };
        self.write(&doc)?;
        drop(guard);
        self.note(now, by, "report", about.as_deref(), &words);
        Ok(id)
    }

    /// Every report, in queue order.
    pub fn reports(&self) -> Vec<Report> {
        let _guard = self.guard();
        self.read().map_or_default(Document::into_queue)
    }

    /// One report.
    pub fn find(&self, id: &str) -> Option<Report> {
        let _guard = self.guard();
        self.read().ok()?.find(id).cloned()
    }

    /// Record what a moderator did with report `id`. The caller has done
    /// the hiding or letting go in the app first.
    pub(crate) fn settle(&self, id: &str, act: Act, by: &str, now: u64) -> anyhow::Result<Report> {
        let guard = self.guard();
        let mut doc = self.read()?;
        let done = doc.settle(id, act, by, now)?;
        self.write(&doc)?;
        drop(guard);
        self.note(now, by, act.as_str(), done.about.as_deref(), &done.id);
        Ok(done)
    }

    /// What holds everyone, as stored (ended holds included until
    /// [`Moderation::lift_due`] clears them).
    pub fn holds(&self) -> BTreeMap<String, Holds> {
        let _guard = self.guard();
        self.read().map_or_default(Document::into_holds)
    }

    /// The mute on `name` that holds now, if any.
    pub fn muted(&self, name: &str, now: u64) -> Option<Hold> {
        let mute = self.holds().remove(name)?.muted;
        mute.filter(|hold| hold.live(now))
    }

    /// The suspension on `name`, if any.
    pub fn suspended(&self, name: &str, now: u64) -> Option<Hold> {
        let suspension = self.holds().remove(name)?.suspended;
        suspension.filter(|hold| hold.live(now))
    }

    /// Mute `name`, or change how long for.
    pub(crate) fn mute(&self, name: &str, hold: Hold) -> anyhow::Result<()> {
        let (at, by, words) = (hold.at, hold.by.clone(), hold.words());
        self.set(name, |holds| holds.muted = Some(hold))?;
        self.note(at, &by, "mute", Some(name), &words);
        Ok(())
    }

    /// Let `name` speak again.
    pub(crate) fn unmute(&self, name: &str, by: &str, now: u64) -> anyhow::Result<()> {
        self.set(name, |holds| holds.muted = None)?;
        self.note(now, by, "unmute", Some(name), "");
        Ok(())
    }

    /// Record a suspension; the caller has disabled the account.
    pub(crate) fn suspend(&self, name: &str, hold: Hold) -> anyhow::Result<()> {
        let (at, by, words) = (hold.at, hold.by.clone(), hold.words());
        self.set(name, |holds| holds.suspended = Some(hold))?;
        self.note(at, &by, "suspend", Some(name), &words);
        Ok(())
    }

    /// Record the end of a suspension; the caller enables the account.
    pub(crate) fn unsuspend(&self, name: &str, by: &str, now: u64) -> anyhow::Result<()> {
        self.set(name, |holds| holds.suspended = None)?;
        self.note(now, by, "unsuspend", Some(name), "");
        Ok(())
    }

    fn set(&self, name: &str, change: impl FnOnce(&mut Holds)) -> anyhow::Result<()> {
        let _guard = self.guard();
        let mut doc = self.read()?;
        doc.hold(name, change);
        self.write(&doc)
    }

    /// End the holds whose time has come: mutes are dropped, and each
    /// suspension that ended is handed to `enable` and dropped once it
    /// says the account is open again. Returns the names let back in.
    pub(crate) fn lift_due(
        &self,
        now: u64,
        mut enable: impl FnMut(&str) -> anyhow::Result<()>,
    ) -> anyhow::Result<Vec<String>> {
        let guard = self.guard();
        let mut doc = self.read()?;
        let lifted = doc.lift_due(now, |name| {
            enable(name)
                .inspect_err(|e| tracing::warn!(error = ?e, name, "a suspension could not end"))
                .is_ok()
        });
        if !lifted.is_empty() {
            self.write(&doc)?;
        }
        drop(guard);
        for name in &lifted.unmuted {
            self.note(now, "box", "mute ended", Some(name), "");
        }
        for name in &lifted.back {
            self.note(now, "box", "suspension ended", Some(name), "");
        }
        Ok(lifted.back)
    }

    /// Whether mail `id` of `name`'s is held.
    pub fn is_held(&self, name: &str, id: &str) -> bool {
        let _guard = self.guard();
        self.read().is_ok_and(|doc| doc.is_held(name, id))
    }

    /// Mark mail `id` of `name`'s held, or let it go.
    pub(crate) fn hold_mail(&self, name: &str, id: &str, held: bool) -> anyhow::Result<()> {
        let _guard = self.guard();
        let mut doc = self.read()?;
        doc.hold_mail(name, id, held);
        self.write(&doc)
    }

    /// Forget everything about a removed person but the log and the
    /// reports they made or were the subject of.
    pub(crate) fn forget(&self, name: &str) -> anyhow::Result<()> {
        let _guard = self.guard();
        let mut doc = self.read()?;
        if doc.forget(name) {
            self.write(&doc)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
