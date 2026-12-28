//! JSON encoding and decoding of rqlite statements, results and rows.

use super::{SqlRow, SqlValue};
use anyhow::{anyhow, bail};
use base64::Engine;
use serde_json::Value;

pub(super) struct Wire;

impl Wire {
    pub(super) fn statement_json(sql: &str, params: &[SqlValue]) -> Value {
        let mut statement = Vec::with_capacity(params.len() + 1);
        statement.push(Value::String(sql.to_owned()));
        statement.extend(params.iter().map(Self::value_json));
        Value::Array(statement)
    }

    fn value_json(value: &SqlValue) -> Value {
        match value {
            SqlValue::Null => Value::Null,
            SqlValue::Int(number) => Value::from(*number),
            SqlValue::Text(text) => Value::String(text.clone()),
            SqlValue::Blob(bytes) => {
                Value::Array(bytes.iter().map(|byte| Value::from(*byte)).collect())
            }
        }
    }

    pub(super) fn check_error(result: &Value) -> anyhow::Result<()> {
        for key in ["error", "error_v2"] {
            let Some(value) = result.get(key) else {
                continue;
            };
            let message = match value {
                Value::String(text) if !text.is_empty() => text.clone(),
                Value::Object(_) => value
                    .get("message")
                    .and_then(Value::as_str)
                    .filter(|text| !text.is_empty())
                    .map_or_else(|| value.to_string(), str::to_owned),
                _ => continue,
            };
            bail!("rqlite error: {message}");
        }
        Ok(())
    }

    /// The result of each of `sent` statements. rqlite answers 200 with an
    /// error and no results while it starts, and that is not "no rows".
    fn results(body: &[u8], sent: usize) -> anyhow::Result<Vec<Value>> {
        let mut document: Value = serde_json::from_slice(body)?;
        Self::check_error(&document)?;
        let Some(Value::Array(results)) = document.get_mut("results").map(Value::take) else {
            bail!("rqlite reply has no results");
        };
        for result in &results {
            Self::check_error(result)?;
        }
        if results.len() != sent {
            bail!("rqlite answered {} of {sent} statements", results.len());
        }
        Ok(results)
    }

    pub(super) fn parse_results(body: &[u8], sent: usize) -> anyhow::Result<Vec<usize>> {
        let mut out = Vec::with_capacity(sent);
        for result in Self::results(body, sent)? {
            let affected = result
                .get("rows_affected")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            out.push(usize::try_from(affected).unwrap_or(usize::MAX));
        }
        Ok(out)
    }

    pub(super) fn parse_rows(body: &[u8]) -> anyhow::Result<Vec<SqlRow>> {
        let results = Self::results(body, 1)?;
        let Some(result) = results.first() else {
            return Ok(Vec::new());
        };
        let types = result.get("types").and_then(Value::as_array);
        let Some(values) = result.get("values").and_then(Value::as_array) else {
            return Ok(Vec::new());
        };
        let mut rows = Vec::with_capacity(values.len());
        for row in values {
            let cells = row
                .as_array()
                .ok_or_else(|| anyhow!("rqlite row is not an array"))?;
            let mut out = Vec::with_capacity(cells.len());
            for (index, cell) in cells.iter().enumerate() {
                let kind = types.and_then(|all| all.get(index)).and_then(Value::as_str);
                out.push(Self::parse_value(cell, kind));
            }
            rows.push(SqlRow::from_values(out));
        }
        Ok(rows)
    }

    fn parse_value(value: &Value, kind: Option<&str>) -> SqlValue {
        match value {
            Value::Null => SqlValue::Null,
            Value::Bool(flag) => SqlValue::Int(i64::from(*flag)),
            Value::Number(number) => number
                .as_i64()
                .map_or_else(|| SqlValue::Text(number.to_string()), SqlValue::Int),
            Value::Array(items) => SqlValue::Blob(
                items
                    .iter()
                    .filter_map(|item| item.as_u64().and_then(|n| u8::try_from(n).ok()))
                    .collect(),
            ),
            Value::String(text) => {
                if kind.is_some_and(|name| name.eq_ignore_ascii_case("blob")) {
                    match base64::engine::general_purpose::STANDARD.decode(text) {
                        Ok(bytes) => SqlValue::Blob(bytes),
                        Err(_) => SqlValue::Text(text.clone()),
                    }
                } else {
                    SqlValue::Text(text.clone())
                }
            }
            Value::Object(_) => SqlValue::Text(value.to_string()),
        }
    }
}
