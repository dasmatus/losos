//! SQL execution behind the mock rqlite HTTP server.

use rusqlite::types::Value as SqliteValue;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::sync::Mutex;

fn param(value: &Value) -> SqliteValue {
    match value {
        Value::Null => SqliteValue::Null,
        Value::Bool(flag) => SqliteValue::Integer(i64::from(*flag)),
        Value::Number(number) => SqliteValue::Integer(number.as_i64().unwrap_or(0)),
        Value::String(text) => SqliteValue::Text(text.clone()),
        Value::Array(items) => SqliteValue::Blob(
            items
                .iter()
                .filter_map(|item| item.as_u64().and_then(|n| u8::try_from(n).ok()))
                .collect(),
        ),
        Value::Object(_) => SqliteValue::Text(value.to_string()),
    }
}

fn params(statement: &Value) -> Vec<SqliteValue> {
    statement
        .as_array()
        .map(|items| items[1..].iter().map(param).collect())
        .unwrap_or_default()
}

pub(super) fn execute(db: &Mutex<Connection>, body: &[u8], atomic: bool) -> (u16, Value) {
    let document: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    let mut conn = db.lock().expect("lock");
    let reply = if atomic {
        match conn.transaction() {
            Ok(tx) => {
                let reply = run_exec(&tx, &document);
                let failed = reply["results"]
                    .as_array()
                    .is_some_and(|rows| rows.iter().any(|row| row.get("error").is_some()));
                if failed {
                    return (500, json!({"error": "transaction failed"}));
                }
                tx.commit().expect("commit");
                reply
            }
            Err(error) => return (500, json!({"error": error.to_string()})),
        }
    } else {
        run_exec(&conn, &document)
    };
    (200, reply)
}

fn run_exec(conn: &Connection, document: &Value) -> Value {
    let mut results = Vec::new();
    for statement in document.as_array().into_iter().flatten() {
        let Some(sql) = statement.get(0).and_then(Value::as_str) else {
            continue;
        };
        match conn.execute(sql, rusqlite::params_from_iter(params(statement))) {
            Ok(affected) => results.push(json!({"rows_affected": affected})),
            Err(error) => results.push(json!({"error": error.to_string()})),
        }
    }
    json!({"results": results})
}

pub(super) fn query(db: &Mutex<Connection>, body: &[u8]) -> (u16, Value) {
    let document: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    let conn = db.lock().expect("lock");
    let mut results = Vec::new();
    for statement in document.as_array().into_iter().flatten() {
        let Some(sql) = statement.get(0).and_then(Value::as_str) else {
            continue;
        };
        match run_query(&conn, sql, params(statement)) {
            Ok(result) => results.push(result),
            Err(error) => results.push(json!({"error": error.to_string()})),
        }
    }
    (200, json!({"results": results}))
}

fn run_query(conn: &Connection, sql: &str, values: Vec<SqliteValue>) -> anyhow::Result<Value> {
    let mut statement = conn.prepare(sql)?;
    let columns = statement.column_count();
    let mut rows = statement.query(rusqlite::params_from_iter(values))?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let mut cells = Vec::with_capacity(columns);
        for index in 0..columns {
            let value: SqliteValue = row.get(index)?;
            cells.push(match value {
                SqliteValue::Null => Value::Null,
                SqliteValue::Integer(n) => json!(n),
                SqliteValue::Real(n) => json!(n),
                SqliteValue::Text(s) => Value::String(s),
                SqliteValue::Blob(b) => Value::Array(b.iter().map(|byte| json!(byte)).collect()),
            });
        }
        out.push(Value::Array(cells));
    }
    Ok(json!({"types": vec![""; columns], "values": out}))
}
