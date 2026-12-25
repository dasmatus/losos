//! The boards a person sees.

use super::Board;
use crate::cloud::store::Result;
use crate::cloud::store::Store;
use losos_db::params;

/// The boards a person sees.
pub(crate) struct Listed;

impl Listed {
    /// The boards a person owns or was given.
    pub(crate) fn list(store: &Store, login: &str) -> Result<Vec<Board>> {
        store.with_db(|db| {
            let mut st = db.prepare(
                "SELECT id, title, color, owner, archived, updated FROM board
                 WHERE owner = ?1 OR id IN (SELECT board_id FROM board_member WHERE login = ?1)
                 ORDER BY archived, title, id",
            )?;
            let rows = st.query_map(params![login], |r| {
                Ok(Board {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    color: r.get(2)?,
                    owner: r.get(3)?,
                    archived: r.get(4)?,
                    updated: r.get(5)?,
                })
            })?;
            Ok(rows.collect::<losos_db::Result<Vec<_>>>()?)
        })
    }
}
