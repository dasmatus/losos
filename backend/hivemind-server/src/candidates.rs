//! On a home box: which paired boxes were sent a person's data while
//! this box was busy, so the others can be told to drop it once the
//! person signs in on one of them.

use turso::Value;

use crate::index::{Index, IndexError};

impl Index {
    /// Remember that `candidate` holds a copy of `person`'s data.
    ///
    /// # Errors
    /// Turso's.
    pub async fn add_candidate(&self, person: &str, candidate: &str) -> Result<(), IndexError> {
        let sql = "INSERT INTO candidates (person, box) VALUES (?1, ?2) ON CONFLICT DO NOTHING";
        self.conn()
            .lock()
            .await
            .execute(sql, (person, candidate))
            .await?;
        Ok(())
    }

    /// The boxes that hold a copy of `person`'s data.
    ///
    /// # Errors
    /// Turso's.
    pub async fn candidates(&self, person: &str) -> Result<Vec<String>, IndexError> {
        let conn = self.conn().lock().await;
        let mut rows = conn
            .query("SELECT box FROM candidates WHERE person = ?1", (person,))
            .await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            if let Value::Text(name) = row.get_value(0)? {
                out.push(name);
            }
        }
        Ok(out)
    }

    /// Forget that `candidate` holds `person`'s data.
    ///
    /// # Errors
    /// Turso's.
    pub async fn drop_candidate(&self, person: &str, candidate: &str) -> Result<(), IndexError> {
        self.conn()
            .lock()
            .await
            .execute(
                "DELETE FROM candidates WHERE person = ?1 AND box = ?2",
                (person, candidate),
            )
            .await?;
        Ok(())
    }
}
