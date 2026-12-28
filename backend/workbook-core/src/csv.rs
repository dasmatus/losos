//! A sheet as CSV. A CSV cell carries no type, and a spreadsheet runs one
//! that starts like a formula, so text that does is marked as text.

use crate::shown::ShownField;
use alloc::borrow::Cow;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::Value;

/// One CSV cell of text, not yet quoted.
struct CsvText<'a>(&'a str);

impl CsvText<'_> {
    /// Whether a spreadsheet would read the text as a formula: it looks past
    /// leading spaces, control characters and the apostrophes that mark text.
    fn reads_as_formula(&self) -> bool {
        let body = self
            .0
            .trim_start_matches('\'')
            .trim_start_matches(|c: char| c.is_whitespace() || c.is_control() || c == '\u{feff}');
        body.starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠']) && !Self::is_figure(body)
    }

    /// A number, a phone number or a lone sign, which no spreadsheet can run:
    /// one sign, then digits, spaces and separators alone, or an exponent.
    fn is_figure(body: &str) -> bool {
        let Some(rest) = body.strip_prefix(['+', '-']) else {
            return false;
        };
        rest.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '\u{a0}' | '.' | ','))
            || body.trim_end().parse::<f64>().is_ok_and(f64::is_finite)
    }

    /// The text as the file holds it. The apostrophe goes on whatever is
    /// already there, so taking one off always gives the cell's own text.
    fn cell(&self) -> String {
        let text = if self.reads_as_formula() {
            Cow::Owned(format!("'{}", self.0))
        } else {
            Cow::Borrowed(self.0)
        };
        if text.contains([',', '"', '\n', '\r']) {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text.into_owned()
        }
    }
}

/// The writer of a sheet's CSV.
pub struct Csv;

impl Csv {
    /// The headers, then a line per row of the grid. Text that starts like a
    /// formula is written behind an apostrophe; numbers and booleans are
    /// written as they are.
    #[must_use]
    pub fn of(fields: &[ShownField<'_>], rows: &[Value]) -> String {
        let mut out = fields
            .iter()
            .map(|field| CsvText(field.name()).cell())
            .collect::<Vec<_>>()
            .join(",");
        out.push('\n');
        for row in rows {
            let line = fields
                .iter()
                .map(|field| match field.value(row) {
                    None | Some(Value::Null) => String::new(),
                    Some(Value::String(text)) => CsvText(text).cell(),
                    Some(other) => other.to_string(),
                })
                .collect::<Vec<_>>()
                .join(",");
            out.push_str(&line);
            out.push('\n');
        }
        out
    }
}

#[cfg(test)]
mod tests;
