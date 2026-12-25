//! Access tokens: made, looked up by their hash, listed and deleted.

use super::{new_token, token_hash, user_row, Exists, Store, Token, User, USER_COLS};
use losos_db::{params, OptionalExtension};

impl Store {
    fn token_row(row: &losos_db::Row<'_>) -> losos_db::Result<Token> {
        let scopes: String = row.get(5)?;
        Ok(Token::build()
            .id(row.get(0)?)
            .user_id(row.get(1)?)
            .name(row.get(2)?)
            .last_eight(row.get(3)?)
            .created(row.get(4)?)
            .scopes(
                scopes
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect(),
            )
            .last_used(row.get(6)?)
            .done())
    }

    /// A new token for `user_id`, and its value, which is never stored and
    /// never shown again.
    pub(crate) fn create_token(
        &self,
        user_id: i64,
        name: &str,
        scopes: &[String],
    ) -> anyhow::Result<(Token, String)> {
        let value = new_token()?;
        let last_eight = value[value.len() - 8..].to_string();
        let conn = self.conn();
        let inserted = conn.execute(
            "INSERT INTO tokens (user_id, name, hash, last_eight, scopes, created)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                user_id,
                name,
                token_hash(&value),
                last_eight,
                scopes.join(","),
                super::super::now()
            ],
        );
        match inserted {
            Err(e) if e.is_unique() => {
                return Err(Exists::new(format!("a token named \"{name}\"")).into())
            }
            other => other?,
        };
        let id = conn.last_insert_rowid();
        let token = conn.query_row(
            "SELECT id, user_id, name, last_eight, created, scopes, last_used
             FROM tokens WHERE id = ?1",
            [id],
            Store::token_row,
        )?;
        Ok((token, value))
    }

    /// Whose token `value` is, and the token. Marks it used.
    pub(crate) fn token_owner(&self, value: &str) -> anyhow::Result<Option<(User, Token)>> {
        let conn = self.conn();
        let token = conn
            .query_row(
                "SELECT id, user_id, name, last_eight, created, scopes, last_used
                 FROM tokens WHERE hash = ?1",
                [token_hash(value)],
                Store::token_row,
            )
            .optional()?;
        let Some(token) = token else { return Ok(None) };
        // Being busy, with a backup taking its copy, refuses nobody.
        match conn.execute(
            "UPDATE tokens SET last_used = ?2 WHERE id = ?1",
            params![token.id(), super::super::now()],
        ) {
            Err(losos_db::Error::Busy(why)) => tracing::info!(why, "a token's last use not noted"),
            noted => drop(noted?),
        }
        let user = conn.query_row(
            &format!("SELECT {USER_COLS} FROM users WHERE id = ?1"),
            [token.user_id()],
            user_row,
        )?;
        Ok(Some((user, token)))
    }

    pub(crate) fn tokens(&self, user_id: i64) -> anyhow::Result<Vec<Token>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, user_id, name, last_eight, created, scopes, last_used
             FROM tokens WHERE user_id = ?1 ORDER BY created, id",
        )?;
        let rows = stmt.query_map([user_id], Store::token_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Delete a token by its id or its name. Whether there was one.
    pub(crate) fn delete_token(&self, user_id: i64, id_or_name: &str) -> anyhow::Result<bool> {
        let n = match id_or_name.parse::<i64>() {
            Ok(id) => self.conn().execute(
                "DELETE FROM tokens WHERE user_id = ?1 AND (id = ?2 OR name = ?3)",
                params![user_id, id, id_or_name],
            )?,
            Err(_) => self.conn().execute(
                "DELETE FROM tokens WHERE user_id = ?1 AND name = ?2",
                params![user_id, id_or_name],
            )?,
        };
        Ok(n > 0)
    }
}
