//! One copy of a volume: a file of tables on Turso's engine, synced. A
//! commit is one transaction, so after a power cut the copy stands at a
//! commit the writer made, never between two.

use std::path::Path;

use losos_db::{params, Connection, Open, OptionalExtension as _, Transaction};

use crate::block::{Block, Version};
use crate::record::Record;

/// A copy's file, open.
pub struct Store {
    pub(crate) db: Connection,
    /// Whether nothing put aside waits to be taken (`staging`).
    pub(crate) whole: bool,
}

/// What a copy knows beside its blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta {
    pub record: Record,
    pub version: Version,
    /// The newest epoch promised, and the box it was promised to.
    pub epoch: u32,
    pub writer: String,
}

/// How many stamps one answer lists at most.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Page {
    Stamps = 100_000,
}

pub(crate) type Sql<Out> = losos_db::Result<Out>;

impl Store {
    /// Make an empty copy of `record` at `path`, which must not exist.
    ///
    /// # Errors
    /// The engine's.
    pub fn create(path: &Path, record: &Record) -> anyhow::Result<Self> {
        let store = Self::connect(path)?;
        store.db.execute_batch(
            "BEGIN;
             CREATE TABLE meta (record TEXT, version INTEGER, epoch INTEGER, writer TEXT);
             CREATE TABLE blocks (place INTEGER PRIMARY KEY, stamp INTEGER, data BLOB);
             CREATE INDEX stamps ON blocks (stamp, place);
             CREATE TABLE staged (place INTEGER PRIMARY KEY, stamp INTEGER, data BLOB);
             COMMIT;",
        )?;
        store.db.execute(
            "INSERT INTO meta VALUES (?1, 0, 0, '')",
            [serde_json::to_string(record)?],
        )?;
        store.make_aside()?;
        Ok(store)
    }

    /// Open the copy at `path`. [`Store::be_whole`] comes before the rest.
    ///
    /// # Errors
    /// The engine's, or the file is no copy.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let store = Self::connect(path)?;
        store.make_aside()?;
        store.owner()?;
        Ok(store)
    }

    fn connect(path: &Path) -> Sql<Self> {
        let db = Open::new().at(path)?;
        db.pragma_update("synchronous", "FULL")?;
        db.pragma_update("cache_size", -2048)?;
        Ok(Self { db, whole: false })
    }

    /// # Errors
    /// The engine's, or the record does not read back.
    pub fn meta(&self) -> anyhow::Result<Meta> {
        let (record, version, epoch, writer): (String, i64, u32, String) = self.db.query_row(
            "SELECT record, version, epoch, writer FROM meta",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
        Ok(Meta {
            record: serde_json::from_str(&record)?,
            version: Version(version),
            epoch,
            writer,
        })
    }

    /// Remember that `epoch` was promised to `writer`.
    ///
    /// # Errors
    /// The engine's.
    pub fn promise(&self, epoch: u32, writer: &str) -> Sql<()> {
        let sql = "UPDATE meta SET epoch = ?1, writer = ?2";
        self.db.execute(sql, params![epoch, writer]).map(drop)
    }

    /// Move the copy to `to` with `blocks`, all of it or nothing.
    ///
    /// # Errors
    /// The engine's.
    pub fn commit(&mut self, to: Version, blocks: &[Block]) -> Sql<()> {
        let change = self.db.transaction()?;
        Self::put(&change, "blocks", blocks)?;
        Self::stand_at(&change, to)?;
        change.commit()
    }

    pub(crate) fn put(change: &Transaction<'_>, table: &str, blocks: &[Block]) -> Sql<()> {
        let sql = format!("INSERT OR REPLACE INTO {table} VALUES (?1, ?2, ?3)");
        let mut insert = change.prepare_cached(&sql)?;
        for block in blocks {
            insert.execute(params![Self::place(block.index), block.stamp.0, block.data])?;
        }
        Ok(())
    }

    pub(crate) fn stand_at(change: &Transaction<'_>, to: Version) -> Sql<()> {
        change
            .execute("UPDATE meta SET version = ?1", [to.0])
            .map(drop)
    }

    /// The blocks at these places; one never written comes back empty.
    ///
    /// # Errors
    /// The engine's.
    pub fn read(&self, places: &[u64]) -> Sql<Vec<Block>> {
        let mut find = self
            .db
            .prepare_cached("SELECT stamp, data FROM blocks WHERE place = ?1")?;
        places
            .iter()
            .map(|index| {
                let found = find
                    .query_row([Self::place(*index)], |row| Ok((row.get(0)?, row.get(1)?)))
                    .optional()?;
                let (stamp, data) = found.unwrap_or_default();
                Ok(Block {
                    index: *index,
                    stamp: Version(stamp),
                    data,
                })
            })
            .collect()
    }

    /// The next stamps past `after`, oldest first, with no data.
    ///
    /// # Errors
    /// The engine's.
    pub fn stamps(&self, after: (Version, u64)) -> Sql<Vec<Block>> {
        let mut list = self.db.prepare_cached(
            "SELECT place, stamp FROM blocks WHERE (stamp, place) > (?1, ?2)
             ORDER BY stamp, place LIMIT ?3",
        )?;
        let from = params![after.0 .0, Self::place(after.1), Page::Stamps as u32];
        let rows = list.query_map(from, |row| {
            Ok(Block {
                index: u64::try_from(row.get::<_, i64>(0)?).unwrap_or_default(),
                stamp: Version(row.get(1)?),
                data: Vec::new(),
            })
        })?;
        rows.collect()
    }

    /// Which of these places were never written.
    ///
    /// # Errors
    /// The engine's.
    pub fn lacks(&self, places: &[u64]) -> Sql<Vec<Block>> {
        let sql = "SELECT 1 FROM blocks WHERE place = ?1";
        let mut find = self.db.prepare_cached(sql)?;
        let mut lacking = Vec::new();
        for index in places {
            if !find.exists([Self::place(*index)])? {
                lacking.push(Block::new(*index, Version::default(), Vec::new()));
            }
        }
        Ok(lacking)
    }

    /// A place as the tables count; a volume is far smaller than 2^63 blocks.
    pub(crate) fn place(index: u64) -> i64 {
        i64::try_from(index).unwrap_or(i64::MAX)
    }
}
