//! rqlite's HTTP API: parameterised execute and query, transactions and
//! startup retries. A node that does not lead passes a request on by
//! itself, so nothing here follows a redirect with the password.

use super::access::RqliteAt;
use super::http::{Http, Reply};
use super::json::Wire;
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
    access: RqliteAt,
    http: Http,
}

impl RqliteClient {
    /// Build a client for the node at `access`.
    ///
    /// # Errors
    /// When the URL cannot be parsed or is not `https://`.
    pub fn new(access: &RqliteAt) -> anyhow::Result<Self> {
        let base = Url::parse(access.url())?;
        if base.scheme() != "https" {
            bail!("rqlite URL must use https://");
        }
        if base.host_str().is_none() {
            bail!("rqlite URL must name a host");
        }
        Ok(Self {
            base,
            access: access.clone(),
            http: Http::default(),
        })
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
        self.http
            .send(&self.access, method, &self.endpoint(suffix), body)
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
        Self::retrying(|| self.post_execute(&body, statements.len(), true).map(|_| ()))
    }

    /// Execute one statement and return rows affected.
    ///
    /// # Errors
    /// When rqlite reports an error.
    pub fn execute(&self, sql: &str, params: &[SqlValue]) -> anyhow::Result<usize> {
        let body = serde_json::to_vec(&json!([Wire::statement_json(sql, params)]))?;
        let results = self.post_execute(&body, 1, false)?;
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
                .map(|(sql, params)| Wire::statement_json(sql, params))
                .collect(),
        );
        let body = serde_json::to_vec(&array)?;
        self.post_execute(&body, statements.len(), true)
    }

    /// Run one query with strong consistency and blob arrays.
    ///
    /// # Errors
    /// When rqlite reports an error or the reply is malformed.
    pub fn query(&self, sql: &str, params: &[SqlValue]) -> anyhow::Result<Vec<SqlRow>> {
        let body = serde_json::to_vec(&json!([Wire::statement_json(sql, params)]))?;
        let reply = self.send("POST", "/db/query?level=strong&blob_array", Some(&body))?;
        if reply.status() != 200 {
            bail!("rqlite query answered HTTP {}", reply.status());
        }
        Wire::parse_rows(reply.body())
    }

    /// Whether the node answers `200` on `/readyz`.
    ///
    /// # Errors
    /// When the node cannot be reached.
    pub fn readyz(&self) -> anyhow::Result<bool> {
        Ok(self.send("GET", "/readyz", None)?.status() == 200)
    }

    fn post_execute(
        &self,
        body: &[u8],
        sent: usize,
        transaction: bool,
    ) -> anyhow::Result<Vec<usize>> {
        let suffix = if transaction {
            "/db/execute?transaction"
        } else {
            "/db/execute"
        };
        let reply = self.send("POST", suffix, Some(body))?;
        if reply.status() != 200 {
            bail!("rqlite execute answered HTTP {}", reply.status());
        }
        Wire::parse_results(reply.body(), sent)
    }
}
