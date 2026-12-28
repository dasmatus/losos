//! How a file is opened.

use crate::guard::Guard;
use crate::idle::Idle;
use crate::wait::Wait;
use crate::{beside::Beside, header::Header, Connection, Error, Result};
use std::fs::File;
use std::path::Path;
use std::time::{Duration, Instant};

/// Opening a file of tables; made when missing unless only read.
#[derive(Debug, Clone, Default)]
pub struct Open {
    read_only: bool,
    shared: bool,
    wait: Duration,
}

impl Open {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Change nothing in the file. While such a connection is open, every
    /// other one this process opens to the same file only reads as well, so
    /// a process that writes to a file must not open it this way. A shared
    /// file is safe only with a reader that may write to it: one that may
    /// not cannot hold its place, and the next to open thinks it is alone.
    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// Let other processes have the file open too, or this one open it more
    /// than once. All of them must open it this way: the engine takes the
    /// file for itself otherwise.
    #[must_use]
    pub fn shared(mut self) -> Self {
        self.shared = true;
        self
    }

    /// How long opening waits for a lock, and a statement for a writer.
    #[must_use]
    pub fn wait(mut self, wait: Duration) -> Self {
        self.wait = wait;
        self
    }

    pub(crate) fn patience(&self) -> Duration {
        self.wait
    }

    /// # Errors
    /// The engine's, a path that is not UTF-8, or a file that shrinks by
    /// itself (`auto_vacuum`) opened for writing: the engine damages one.
    pub fn at(&self, path: &Path) -> Result<Connection> {
        let start = Instant::now();
        loop {
            match self.once(path) {
                // Another process emptied the log while it was being read.
                Err(Error::Engine(why))
                    if self.shared
                        && why.to_string().contains("short read on WAL")
                        && start.elapsed() < self.wait =>
                {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(Error::Busy(_)) if start.elapsed() < self.wait => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                done => return done,
            }
        }
    }

    fn once(&self, path: &Path) -> Result<Connection> {
        let name = path
            .to_str()
            .ok_or_else(|| Error::file(path, "the path is not UTF-8"))?;
        // A second process can meet the engine's note for sharing (`-tshm`)
        // half made and call the file damaged, so they come in one by one.
        let turn = Beside::of(path).folder()?;
        turn.lock()?;
        Idle::new(path).refuse_kept_here()?;
        if !self.shared && Idle::new(path).is_open_here() {
            let why = "this program has it open already; use that connection, or Open::shared";
            return Err(Error::Busy(format!("{name}: {why}")));
        }
        if !self.read_only && path.exists() {
            Self::refuse_shrinking(&File::open(path)?, path)?;
        }
        if !self.shared {
            let connection = self.connect(name)?;
            Idle::new(path).refuse_journal()?;
            self.keep_names(&turn)?;
            return Ok(connection);
        }
        let guard = Guard::take(path, self.read_only)?;
        Idle::new(path).refuse_journal()?;
        if let Some(guard) = &guard {
            if guard.forget_the_log(path)? && self.read_only {
                // The engine makes the note only for a writer, and without
                // one a reader does not see what others write.
                let mut writer = self.clone();
                writer.read_only = false;
                Self::look(&writer.connect(name)?)?;
                Beside::of(path).give_back()?;
            }
        }
        if !self.read_only {
            self.first_page(name)?;
        }
        let connection = self.connect(name)?.guarded(guard);
        Self::look(&connection)?;
        if !self.read_only {
            Beside::of(path).give_back()?;
        }
        self.keep_names(&turn)?;
        Ok(connection)
    }

    /// Put the names of a new file and its log on the disk. The engine makes
    /// both when it opens and syncs only what is in them, so a power cut
    /// could take a file whose rows were committed. Done at every open:
    /// whoever made them may have been killed before this.
    fn keep_names(&self, folder: &File) -> Result<()> {
        if self.read_only {
            return Ok(());
        }
        Ok(folder.sync_all()?)
    }

    /// The engine takes its place among the others at the first question.
    fn look(connection: &Connection) -> Result<()> {
        connection.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))
    }

    pub(crate) fn refuse_shrinking(tables: &File, path: &Path) -> Result<()> {
        if Header::shrinks(tables)? {
            let why = "made with auto_vacuum; copy its rows into a new file";
            return Err(Error::file(path, why));
        }
        Ok(())
    }

    /// Processes that share a file without a first page each make their own,
    /// and rows kept on the one that loses are gone. So a file gets its
    /// first page here, before a second process can come in.
    fn first_page(&self, name: &str) -> Result<()> {
        let first = self.connect(name)?;
        let pages: i64 = first.pragma_query_value("page_count", |row| row.get(0))?;
        if pages == 0 {
            first.pragma_update("user_version", 0_i64)?;
        }
        Ok(())
    }

    fn connect(&self, name: &str) -> Result<Connection> {
        let connection = Connection::new(self.engine(name)?.connect()?);
        connection.busy_timeout(self.wait)?;
        Ok(connection)
    }

    /// Whether the engine refuses only for a moment: another process is
    /// opening the file, or a thread here has not finished closing it.
    fn passes(why: &str) -> bool {
        why.contains("Locking error") || why.contains("duplicate same-process shared WAL")
    }

    /// The engine on the file. Two processes that open one file at the same
    /// moment can refuse each other, so a lock is waited for as well.
    fn engine(&self, name: &str) -> Result<turso::Database> {
        let start = Instant::now();
        loop {
            let engine = turso::Builder::new_local(name)
                .read_only(self.read_only)
                .experimental_multiprocess_wal(self.shared)
                .experimental_vacuum(true)
                .experimental_autovacuum(true)
                .experimental_without_rowid(true)
                .experimental_index_method(true);
            match Wait::on(engine.build()) {
                Err(turso::Error::Error(why))
                    if Self::passes(&why) && start.elapsed() < self.wait =>
                {
                    std::thread::sleep(Duration::from_millis(20));
                }
                done => return Ok(done?),
            }
        }
    }
}
