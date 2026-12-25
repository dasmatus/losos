//! The tokens table of [`Grants`]: one row per access or refresh token,
//! tied together by the grant they came from, so ending a grant ends
//! every token of it.

use super::codes::Opaque;
use super::store::Grants;
use crate::signon::rules::Level;
use crate::signon::sql::SqlValue;

/// A token as stored.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(grant_id, client, name, scope, host, issued, expires, used),
    copy(kind, level),
    take(name)
)]
pub struct TokenRow {
    kind: Opaque,
    grant_id: String,
    client: String,
    name: String,
    scope: String,
    host: String,
    issued: u64,
    expires: u64,
    /// A refresh token that was already traded for a new pair.
    used: bool,
    /// How far the session that allowed it had got.
    level: Level,
}

/// A new pair to keep: the access token's digest and expiry, and the
/// refresh token's when there is one.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct Pair {
    grant_id: String,
    client: String,
    name: String,
    scope: String,
    host: String,
    level: Level,
    issued: u64,
    access: (String, u64),
    refresh: Option<(String, u64)>,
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

    fn insert_pair(
        pair: &Pair,
        kind: Opaque,
        digest: &str,
        expires: u64,
    ) -> (&'static str, Vec<SqlValue>) {
        (
            "INSERT INTO tokens
               (digest, kind, grant_id, client, name, scope, host, issued, expires, used, level)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10)",
            vec![
                SqlValue::text(digest),
                SqlValue::Int(Self::kind_number(kind)),
                SqlValue::text(&pair.grant_id),
                SqlValue::text(&pair.client),
                SqlValue::text(&pair.name),
                SqlValue::text(&pair.scope),
                SqlValue::text(&pair.host),
                SqlValue::Int(Self::stamp(pair.issued)),
                SqlValue::Int(Self::stamp(expires)),
                SqlValue::Int(i64::from(pair.level.number())),
            ],
        )
    }

    /// Keep `pair`, marking `replacing` used and ending the grant's older
    /// access tokens in one transaction; false when it was used already.
    ///
    /// # Errors
    /// When the store fails.
    pub fn issue(&self, pair: &Pair, replacing: Option<&str>) -> anyhow::Result<bool> {
        if let Some(old) = replacing {
            let marked = self.db().execute(
                "UPDATE tokens SET used = 1 WHERE digest = ?1 AND kind = 2 AND used = 0",
                &[SqlValue::text(old)],
            )?;
            if marked != 1 {
                return Ok(false);
            }
        }
        let mut statements = Vec::with_capacity(3);
        if replacing.is_some() {
            statements.push((
                "DELETE FROM tokens WHERE grant_id = ?1 AND kind = 1",
                vec![SqlValue::text(&pair.grant_id)],
            ));
        }
        statements.push(Self::insert_pair(
            pair,
            Opaque::Access,
            &pair.access.0,
            pair.access.1,
        ));
        if let Some((digest, expires)) = &pair.refresh {
            statements.push(Self::insert_pair(pair, Opaque::Refresh, digest, *expires));
        }
        self.db().transaction(&statements)?;
        Ok(true)
    }

    /// The token with this digest, expired or not.
    ///
    /// # Errors
    /// When the store fails.
    pub fn token(&self, digest: &str) -> anyhow::Result<Option<TokenRow>> {
        let row = self.db().query_opt(
            "SELECT kind, grant_id, client, name, scope, host, issued, expires, used, level
             FROM tokens WHERE digest = ?1",
            &[SqlValue::text(digest)],
        )?;
        row.map(|row| {
            Ok(TokenRow {
                kind: Self::kind_of(row.int(0)?),
                grant_id: row.text(1)?,
                client: row.text(2)?,
                name: row.text(3)?,
                scope: row.text(4)?,
                host: row.text(5)?,
                issued: Self::seconds(row.int(6)?),
                expires: Self::seconds(row.int(7)?),
                used: row.bool(8)?,
                level: Level::from_number(row.int(9)?).unwrap_or(Level::OneFactor),
            })
        })
        .transpose()
    }

    /// End every token of one grant.
    ///
    /// # Errors
    /// When the store fails.
    pub fn end_grant(&self, grant_id: &str) -> anyhow::Result<usize> {
        self.db().execute(
            "DELETE FROM tokens WHERE grant_id = ?1",
            &[SqlValue::text(grant_id)],
        )
    }

    /// End one token.
    ///
    /// # Errors
    /// When the store fails.
    pub fn end_token(&self, digest: &str) -> anyhow::Result<usize> {
        self.db().execute(
            "DELETE FROM tokens WHERE digest = ?1",
            &[SqlValue::text(digest)],
        )
    }

    /// End every token of `name`, as when they are removed or held.
    ///
    /// # Errors
    /// When the store fails.
    pub fn end_person(&self, name: &str) -> anyhow::Result<usize> {
        self.db().execute(
            "DELETE FROM tokens WHERE name = ?1",
            &[SqlValue::text(name)],
        )
    }

    /// Delete every token and device code past its expiry at `now`.
    ///
    /// # Errors
    /// When the store fails.
    pub fn sweep(&self, now: u64) -> anyhow::Result<usize> {
        let now = SqlValue::Int(Self::stamp(now));
        let tokens = self.db().execute(
            "DELETE FROM tokens WHERE expires <= ?1",
            std::slice::from_ref(&now),
        )?;
        let codes = self
            .db()
            .execute("DELETE FROM device_codes WHERE expires <= ?1", &[now])?;
        Ok(tokens + codes)
    }
}
