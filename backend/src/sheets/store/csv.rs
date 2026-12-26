//! A sheet as CSV. A CSV cell carries no type, and a spreadsheet runs one
//! that starts like a formula, so text that does is marked as text.

use super::Store;
use serde_json::Value;
use std::borrow::Cow;

#[cfg(test)]
mod tests;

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

impl Store {
    /// A plain CSV view of the same grid, with human column names. Text that
    /// starts like a formula is written behind an apostrophe; numbers and
    /// booleans are written as they are.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn csv(&self, sheet: &str) -> Result<String, String> {
        let fields = self.fields(sheet)?;
        let mut out = fields
            .iter()
            .map(|field| CsvText(&field.name).cell())
            .collect::<Vec<_>>()
            .join(",");
        out.push('\n');
        for row in self.rows(sheet)? {
            let line = fields
                .iter()
                .map(|field| {
                    let value = row
                        .get("cells")
                        .and_then(|cells| cells.get(&field.column))
                        .and_then(|cell| cell.get("value").or_else(|| cell.get("raw")));
                    match value {
                        None | Some(Value::Null) => String::new(),
                        Some(Value::String(text)) => CsvText(text).cell(),
                        Some(other) => other.to_string(),
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            out.push_str(&line);
            out.push('\n');
        }
        Ok(out)
    }
}
