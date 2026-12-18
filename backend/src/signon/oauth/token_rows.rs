//! The tokens table of [`Grants`]: one row per access or refresh token,
//! tied together by the grant they came from, so ending a grant ends
//! every token of it.

use super::codes::Opaque;
use super::store::Grants;
use rusqlite::{params, OptionalExtension};

/// A token as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenRow {
    pub kind: Opaque,
    pub grant_id: String,
    pub client: String,
    pub name: String,
    pub scope: String,
    pub host: String,
    pub issued: u64,
    pub expires: u64,
    /// A refresh token that was already traded for a new pair.
    pub used: bool,
}

/// A new pair to keep: the access token's digest and expiry, and the
/// refresh token's when there is one.
#[derive(Debug, Clone)]
pub struct Pair {
    pub grant_id: String,
    pub client: String,
    pub name: String,
    pub scope: String,
    pub host: String,
    pub issued: u64,
    pub access: (String, u64),
    pub refresh: Option<(String, u64)>,
}

impl Grants {
    fn kind_number(kind: Opaque) -> i64 {
        match kind {
            Opaque::Access => 1,
            Opaque::Refresh => 2,
            Opaque::Device => 3,
        }
    }

    fn kind_of(number: i64) -> Opaque {
        match number {
            1 => Opaque::Access,
            2 => Opaque::Refresh,
            _ => Opaque::Device,
        }
    }

    /// Keep `pair`. With `replacing`, that refresh token is marked used and
    /// the grant's older access tokens end, in one transaction; false, and
    /// nothing kept, when it was used already.
    /// # Errors
    /// When SQLite fails.
    pub fn issue(&self, pair: &Pair, replacing: Option<&str>) -> anyhow::Result<bool> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        if let Some(old) = replacing {
            let marked = tx.execute(
                "UPDATE tokens SET used = 1 WHERE digest = ?1 AND kind = 2 AND used = 0",
                params![old],
            )?;
            if marked != 1 {
                return Ok(false);
            }
            tx.execute(
                "DELETE FROM tokens WHERE grant_id = ?1 AND kind = 1",
                params![pair.grant_id],
            )?;
        }
        let rows = std::iter::once((Opaque::Access, &pair.access)).chain(
            pair.refresh
                .as_ref()
                .map(|refresh| (Opaque::Refresh, refresh)),
        );
        for (kind, (digest, expires)) in rows {
            tx.execute(
                "INSERT INTO tokens
                   (digest, kind, grant_id, client, name, scope, host, issued, expires, used)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0)",
                params![
                    digest,
                    Self::kind_number(kind),
                    pair.grant_id,
                    pair.client,
                    pair.name,
                    pair.scope,
                    pair.host,
                    Self::stamp(pair.issued),
                    Self::stamp(*expires),
                ],
            )?;
        }
        tx.commit()?;
        Ok(true)
    }

    /// The token with this digest, expired or not.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn token(&self, digest: &str) -> anyhow::Result<Option<TokenRow>> {
        Ok(self
            .lock()
            .query_row(
                "SELECT kind, grant_id, client, name, scope, host, issued, expires, used
                 FROM tokens WHERE digest = ?1",
                params![digest],
                |row| {
                    Ok(TokenRow {
                        kind: Self::kind_of(row.get(0)?),
                        grant_id: row.get(1)?,
                        client: row.get(2)?,
                        name: row.get(3)?,
                        scope: row.get(4)?,
                        host: row.get(5)?,
                        issued: Self::seconds(row.get(6)?),
                        expires: Self::seconds(row.get(7)?),
                        used: row.get(8)?,
                    })
                },
            )
            .optional()?)
    }

    /// End every token of one grant.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn end_grant(&self, grant_id: &str) -> anyhow::Result<usize> {
        Ok(self
            .lock()
            .execute("DELETE FROM tokens WHERE grant_id = ?1", params![grant_id])?)
    }

    /// End one token.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn end_token(&self, digest: &str) -> anyhow::Result<usize> {
        Ok(self
            .lock()
            .execute("DELETE FROM tokens WHERE digest = ?1", params![digest])?)
    }

    /// End every token of `name`, as when they are removed or held.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn end_person(&self, name: &str) -> anyhow::Result<usize> {
        Ok(self
            .lock()
            .execute("DELETE FROM tokens WHERE name = ?1", params![name])?)
    }

    /// Delete every token and device code past its expiry at `now`.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn sweep(&self, now: u64) -> anyhow::Result<usize> {
        let conn = self.lock();
        let now = Self::stamp(now);
        let tokens = conn.execute("DELETE FROM tokens WHERE expires <= ?1", params![now])?;
        let codes = conn.execute("DELETE FROM device_codes WHERE expires <= ?1", params![now])?;
        Ok(tokens + codes)
    }
}
