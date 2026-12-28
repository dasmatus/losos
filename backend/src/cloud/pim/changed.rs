//! What changed in a collection since a sync.

use super::{Changes, Collection};
use crate::cloud::store::Result;
use crate::cloud::store::Store;
use losos_db::params;

/// What changed in a collection since a sync.
pub(crate) struct Changed;

impl Changed {
    /// Every name changed or deleted after sync token `since`. `None` when the
    /// token is not one this collection gave out (the client starts over).
    pub(crate) fn changes_since(
        store: &Store,
        collection: &Collection,
        since: i64,
    ) -> Result<Option<Changes>> {
        if since > collection.sync || since < 1 {
            return Ok(None);
        }
        store.with_db(|db| {
            let mut st = db.prepare(
                "SELECT uri, deleted FROM dav_change WHERE collection = ?1 AND sync > ?2
                 ORDER BY sync",
            )?;
            let mut last: std::collections::BTreeMap<String, bool> =
                std::collections::BTreeMap::default();
            for row in st.query_map(params![collection.id, since], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?))
            })? {
                let (uri, deleted) = row?;
                last.insert(uri, deleted);
            }
            let mut out = Changes::default();
            for (uri, deleted) in last {
                if deleted {
                    out.deleted.push(uri);
                } else {
                    out.changed.push(uri);
                }
            }
            Ok(Some(out))
        })
    }
}
