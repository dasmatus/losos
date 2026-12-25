//! How many articles the tests find.

use super::*;

impl Store {
    pub(crate) fn article_count(&self, author: &str) -> Result<i64> {
        Ok(self.db().query_row(
            "SELECT COUNT(*) FROM articles WHERE author = ?1",
            [author],
            |r| r.get(0),
        )?)
    }
}
