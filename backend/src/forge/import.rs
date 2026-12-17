//! Forgejo's records, carried into LosOS Repos once, on the first start after
//! a box stops running Forgejo (`losos-repos import-forgejo`, run by
//! `losos-repos-forgejo-import.service` in modules/repos.nix).
//!
//! The unit exports the tables below from Forgejo's database as JSON, one
//! array of rows per table (`<from>/tables/<table>.json`, the shape both
//! `psql`'s `json_agg` and `sqlite3 -json` give), next to a full dump of the
//! database and a copy of the attachments. This reads the JSON and writes
//! what LosOS Repos has a place for: accounts, repositories, collaborators,
//! tokens (hashed as Forgejo hashed them, so they keep working), labels,
//! issues, pull requests, comments, assignees and attachments.
//!
//! Nothing is lost quietly. Every table read is counted, every row not
//! carried over is counted with the reason, and the report says so
//! (`<from>/import.json`); the full dump stays beside it. Every imported row
//! remembers its Forgejo id (`forgejo_ids`), so running it again changes
//! nothing that is already there.

use super::db::Store;
use rusqlite::{params, OptionalExtension, Transaction};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// The tables the unit exports. The order is the order they are read in.
pub const TABLES: &[&str] = &[
    "user",
    "org_user",
    "repository",
    "collaboration",
    "access_token",
    "label",
    "issue",
    "pull_request",
    "comment",
    "issue_label",
    "issue_assignees",
    "attachment",
    "milestone",
    "release",
];

/// What happened, table by table.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    /// Rows Forgejo had, per table.
    pub forgejo: BTreeMap<String, usize>,
    /// Rows now in LosOS Repos (this run or an earlier one), per table.
    pub imported: BTreeMap<String, usize>,
    /// Every row left out, and why, in plain words.
    pub not_imported: Vec<String>,
}

impl Report {
    fn note(&mut self, line: String) {
        tracing::warn!("{line}");
        self.not_imported.push(line);
    }

    fn count(&mut self, table: &str) {
        *self.imported.entry(table.to_string()).or_default() += 1;
    }
}

type Row = serde_json::Map<String, Value>;

fn int(row: &Row, key: &str) -> i64 {
    match row.get(key) {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        Some(Value::Bool(b)) => i64::from(*b),
        _ => 0,
    }
}

fn text(row: &Row, key: &str) -> String {
    match row.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// Postgres says `true`, SQLite says `1`.
fn flag(row: &Row, key: &str) -> bool {
    match row.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => matches!(s.as_str(), "t" | "true" | "1"),
        _ => false,
    }
}

/// A Unix time as the records keep times; 0 (never) as now.
fn time(row: &Row, key: &str) -> String {
    let secs = int(row, key);
    if secs <= 0 {
        return super::now();
    }
    chrono::DateTime::from_timestamp(secs, 0).map_or_else(super::now, |t| {
        t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    })
}

fn read_table(from: &Path, table: &str) -> anyhow::Result<Vec<Row>> {
    let path = from.join("tables").join(format!("{table}.json"));
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(anyhow::anyhow!("reading {}: {e}", path.display())),
    };
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    let doc: Value = serde_json::from_str(&text)
        .map_err(|e| anyhow::anyhow!("{} is not JSON: {e}", path.display()))?;
    match doc {
        Value::Array(rows) => Ok(rows
            .into_iter()
            .filter_map(|r| match r {
                Value::Object(o) => Some(o),
                _ => None,
            })
            .collect()),
        Value::Null => Ok(Vec::new()),
        _ => anyhow::bail!("{} is not a list of rows", path.display()),
    }
}

/// Forgejo's scopes as LosOS Repos knows them. Families LosOS Repos has no use
/// for (packages, notifications, organisations, `ActivityPub`) are dropped.
fn scopes(forgejo: &str) -> Vec<String> {
    let mut out: Vec<String> = forgejo
        .split(',')
        .map(str::trim)
        .filter(|s| {
            *s == "all"
                || s.split_once(':').is_some_and(|(level, family)| {
                    matches!(level, "read" | "write")
                        && super::auth::SCOPE_FAMILIES.contains(&family)
                })
        })
        .map(str::to_string)
        .collect();
    out.sort();
    out.dedup();
    out
}

fn mapped(tx: &Transaction<'_>, kind: &str, forgejo_id: i64) -> rusqlite::Result<Option<i64>> {
    tx.query_row(
        "SELECT local_id FROM forgejo_ids WHERE kind = ?1 AND forgejo_id = ?2",
        params![kind, forgejo_id],
        |r| r.get(0),
    )
    .optional()
}

fn remember(tx: &Transaction<'_>, kind: &str, forgejo_id: i64, local: i64) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT OR REPLACE INTO forgejo_ids (kind, forgejo_id, local_id) VALUES (?1, ?2, ?3)",
        params![kind, forgejo_id, local],
    )?;
    Ok(())
}

mod access;
mod accounts;
mod attachments;
mod comments;
mod issues;
mod repositories;

type Tables = BTreeMap<&'static str, Vec<Row>>;

/// One import: its transaction, the exported tables and what it found.
struct Run<'a, 'c> {
    tx: &'a Transaction<'c>,
    tables: &'a Tables,
    report: Report,
}

/// Read the export in `from` into `store`, attachments into
/// `<state_dir>/attachments/`, in one transaction: a failure leaves LosOS
/// Repos as it was, and the next start tries again.
/// # Errors
/// An export that cannot be read, a database error or a failed copy.
pub fn import(store: &Store, state_dir: &Path, from: &Path) -> anyhow::Result<Report> {
    let mut tables = Tables::new();
    for t in TABLES {
        tables.insert(*t, read_table(from, t)?);
    }
    let mut report = Report::default();
    // What the export itself could not do (no database found, a table
    // missing), one line each.
    if let Ok(text) = std::fs::read_to_string(from.join("export-notes.txt")) {
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            report.note(line.to_string());
        }
    }
    for (t, rows) in &tables {
        report.forgejo.insert((*t).to_string(), rows.len());
    }
    let mut conn = store.conn();
    let tx = conn.transaction()?;
    let mut run = Run {
        tx: &tx,
        tables: &tables,
        report,
    };
    run.accounts()?;
    let repo_owner = run.repositories(&state_dir.join("repositories"))?;
    run.forks()?;
    run.collaborators(&repo_owner)?;
    run.tokens()?;
    run.labels()?;
    run.issues()?;
    run.pulls()?;
    run.comments()?;
    run.issue_links()?;
    run.attachments(from, &state_dir.join("attachments"))?;
    let mut report = run.report;
    for (table, what) in [("milestone", "milestones"), ("release", "releases")] {
        let n = tables[table].len();
        if n > 0 {
            report.note(format!(
                "{n} {what} were not carried over (LosOS Repos has none); they are in the \
                 database dump."
            ));
        }
    }
    tx.commit()?;
    Ok(report)
}

#[cfg(test)]
mod tests;
