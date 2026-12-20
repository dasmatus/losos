//! rqlite's HTTP API: parameterised execute and query, transactions,
//! leader redirects and startup retries.

use super::http::{self, Reply};
use super::json::{parse_results, parse_rows, statement_json};
use super::{SqlRow, SqlValue};
use anyhow::bail;
use serde_json::json;
use url::Url;

#[derive(Clone, Copy)]
enum Retry {
    Five,
}

impl Retry {
    fn tries(self) -> u32 {
        match self {
            Self::Five => 5,
        }
    }

    fn pause(self) {
        let millis = match self {
            Self::Five => 200,
        };
        std::thread::sleep(std::time::Duration::from_millis(millis));
    }
}

pub struct RqliteClient {
    base: Url,
}

impl RqliteClient {
    /// Build a client for an `http://` rqlite base URL.
    ///
    /// # Errors
    /// When the URL cannot be parsed or is not `http://`.
    pub fn new(url: &str) -> anyhow::Result<Self> {
        let base = Url::parse(url)?;
        if base.scheme() != "http" {
            bail!("rqlite URL must use http://");
        }
        if base.host_str().is_none() {
            bail!("rqlite URL must name a host");
        }
        Ok(Self { base })
    }

    fn endpoint(&self, suffix: &str) -> Url {
        let mut url = self.base.clone();
        let root = self.base.path().trim_end_matches('/');
        let (path, query) = suffix.split_once('?').unwrap_or((suffix, ""));
        url.set_path(&format!("{root}{path}"));
        url.set_query((!query.is_empty()).then_some(query));
        url
    }

    fn send(&self, method: &str, suffix: &str, body: Option<&[u8]>) -> anyhow::Result<Reply> {
        let mut url = self.endpoint(suffix);
        for _ in 0..=3 {
            let reply = http::send(method, &url, body)?;
            if matches!(reply.status, 301 | 302 | 307 | 308) {
                if let Some(location) = &reply.location {
                    url = url.join(location)?;
                    continue;
                }
            }
            return Ok(reply);
        }
        bail!("too many redirects from rqlite")
    }

    fn retrying<T>(mut work: impl FnMut() -> anyhow::Result<T>) -> anyhow::Result<T> {
        let mut attempt = 0;
        loop {
            attempt += 1;
            match work() {
                Ok(value) => return Ok(value),
                Err(error) if attempt >= Retry::Five.tries() => return Err(error),
                Err(_) => Retry::Five.pause(),
            }
        }
    }

    /// Run statements in a transaction, retrying while rqlite starts.
    ///
    /// # Errors
    /// When rqlite still refuses after the retries.
    pub fn execute_batch(&self, statements: &[&str]) -> anyhow::Result<()> {
        let array = serde_json::Value::Array(statements.iter().map(|sql| json!([sql])).collect());
        let body = serde_json::to_vec(&array)?;
        Self::retrying(|| self.post_execute(&body, true).map(|_| ()))
    }

    /// Execute one statement and return rows affected.
    ///
    /// # Errors
    /// When rqlite reports an error.
    pub fn execute(&self, sql: &str, params: &[SqlValue]) -> anyhow::Result<usize> {
        let body = serde_json::to_vec(&json!([statement_json(sql, params)]))?;
        let results = self.post_execute(&body, false)?;
        Ok(results.first().copied().unwrap_or(0))
    }

    /// Run statements atomically and return each rows affected.
    ///
    /// # Errors
    /// When rqlite reports an error.
    pub fn transaction(&self, statements: &[(&str, Vec<SqlValue>)]) -> anyhow::Result<Vec<usize>> {
        let array = serde_json::Value::Array(
            statements
                .iter()
                .map(|(sql, params)| statement_json(sql, params))
                .collect(),
        );
        let body = serde_json::to_vec(&array)?;
        self.post_execute(&body, true)
    }

    /// Run one query with strong consistency and blob arrays.
    ///
    /// # Errors
    /// When rqlite reports an error or the reply is malformed.
    pub fn query(&self, sql: &str, params: &[SqlValue]) -> anyhow::Result<Vec<SqlRow>> {
        let body = serde_json::to_vec(&json!([statement_json(sql, params)]))?;
        let reply = self.send("POST", "/db/query?level=strong&blob_array", Some(&body))?;
        if reply.status != 200 {
            bail!("rqlite query answered HTTP {}", reply.status);
        }
        parse_rows(&reply.body)
    }

    /// Whether the node answers `200` on `/readyz`.
    ///
    /// # Errors
    /// When the node cannot be reached.
    pub fn readyz(&self) -> anyhow::Result<bool> {
        Ok(self.send("GET", "/readyz", None)?.status == 200)
    }

    fn post_execute(&self, body: &[u8], transaction: bool) -> anyhow::Result<Vec<usize>> {
        let suffix = if transaction {
            "/db/execute?transaction"
        } else {
            "/db/execute"
        };
        let reply = self.send("POST", suffix, Some(body))?;
        if reply.status != 200 {
            bail!("rqlite execute answered HTTP {}", reply.status);
        }
        parse_results(&reply.body)
    }
}
