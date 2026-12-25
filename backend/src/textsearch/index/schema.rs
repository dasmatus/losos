//! The tables of the index.

use losos_db::{Connection, Result};

/// The version of the tables; an index of another one is made again.
#[derive(Debug, Clone, Copy)]
pub(super) enum Schema {
    Current = 2,
}

impl Schema {
    pub(super) fn fits(tables: &Connection) -> Result<bool> {
        let version: i64 = tables.pragma_query_value("user_version", |row| row.get(0))?;
        Ok(version == Self::Current as i64)
    }

    /// Make the tables, empty, in place of those of another version.
    pub(super) fn make(tables: &Connection) -> Result<()> {
        tables.execute_batch(
            "DROP TABLE IF EXISTS files;
                 DROP TABLE IF EXISTS texts;
                 DROP TABLE IF EXISTS segment;
                 DROP TABLE IF EXISTS block;
                 DROP TABLE IF EXISTS meta;
                 -- text: its row in texts, if the file has text.
                 CREATE TABLE files (
                     path  TEXT PRIMARY KEY,
                     mtime INTEGER NOT NULL,
                     size  INTEGER NOT NULL,
                     text  INTEGER,
                     words INTEGER NOT NULL
                 );
                 -- AUTOINCREMENT: segments still name the texts that are gone.
                 CREATE TABLE texts (
                     id   INTEGER PRIMARY KEY AUTOINCREMENT,
                     path TEXT NOT NULL,
                     text TEXT NOT NULL
                 );
                 CREATE TABLE segment (
                     id     INTEGER PRIMARY KEY,
                     level  INTEGER NOT NULL,
                     ready  INTEGER NOT NULL,
                     files  INTEGER NOT NULL,
                     blocks INTEGER NOT NULL
                 );
                 -- id: see Segment::key. first: the first word in it.
                 CREATE TABLE block (
                     id      INTEGER PRIMARY KEY,
                     first   TEXT NOT NULL,
                     entries BLOB NOT NULL
                 );
                 CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        )?;
        tables.pragma_update("user_version", Self::Current as i64)
    }
}
