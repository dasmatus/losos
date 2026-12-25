//! `document.mdx`: every MDX cell of a workbook under its coordinates.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write as _;

/// One MDX cell: its sheet, its column, its row and its source.
pub type MdxCell = (String, String, u64, String);

/// The document, as it is written.
pub struct MdxDocument {
    text: String,
}

impl MdxDocument {
    /// A document with no cell yet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            text: String::from(
                "<!-- LosOS Sheets MDX cells. Generated: coordinates are sheet/column/row. -->\n",
            ),
        }
    }

    /// Adds one cell.
    /// # Errors
    /// When its source holds the fence that would close it.
    pub fn add(&mut self, sheet: &str, column: &str, row: u64, source: &str) -> Result<(), String> {
        // The source itself can contain the closing fence with fewer
        // tildes; four in a row is reserved by the exporter.
        if source.contains("\n~~~~") {
            return Err("an MDX cell contains the document fence".to_string());
        }
        let _ = write!(self.text, "\n## {sheet}/{column}/{row}\n\n~~~~mdx\n");
        self.text.push_str(source);
        self.text.push_str("\n~~~~\n");
        Ok(())
    }

    /// The document's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether a rendered cell has no script, handler or frame left in it.
    /// # Errors
    /// When it has one.
    pub fn check_rendered(html: &str) -> Result<(), String> {
        let html = html.to_ascii_lowercase();
        for marker in ["<script", "onerror=", "onload=", "javascript:", "<iframe"] {
            if html.contains(marker) {
                return Err("MDX cell did not pass sanitization".to_string());
            }
        }
        Ok(())
    }

    /// Splits the generated MDX document into its cells. Only the generated
    /// shape is accepted; arbitrary headings are ignored so a hand-edited
    /// document cannot invent fields. `id_ok` says whether a sheet's id is one.
    /// # Errors
    /// When coordinates or fences are not as they were generated.
    pub fn cells(source: &str, id_ok: impl Fn(&str) -> bool) -> Result<Vec<MdxCell>, String> {
        let mut out = Vec::new();
        let mut current: Option<(String, String, u64)> = None;
        let mut body: Option<String> = None;
        for line in source.lines() {
            if let Some(coords) = line.strip_prefix("## ") {
                let parts = coords.split('/').collect::<Vec<_>>();
                if parts.len() != 3
                    || !id_ok(parts[0])
                    || !parts[1].starts_with('c')
                    || !parts[1][1..].chars().all(|digit| digit.is_ascii_digit())
                {
                    return Err(format!("bad MDX cell coordinates {coords:?}"));
                }
                let row = parts[2]
                    .parse::<u64>()
                    .map_err(|_| "bad MDX row".to_string())?;
                current = Some((parts[0].to_string(), parts[1].to_string(), row));
                continue;
            }
            if line == "~~~~mdx" {
                if current.is_none() || body.is_some() {
                    return Err("unexpected MDX fence".to_string());
                }
                body = Some(String::new());
                continue;
            }
            if line == "~~~~" {
                let (coords, text) = (current.take(), body.take());
                match (coords, text) {
                    (Some((sheet, col, row)), Some(text)) => out.push((sheet, col, row, text)),
                    _ => return Err("unbalanced MDX fence".to_string()),
                }
                continue;
            }
            if let Some(text) = body.as_mut() {
                text.push_str(line);
                text.push('\n');
            }
        }
        if current.is_some() || body.is_some() {
            return Err("unfinished MDX cell".to_string());
        }
        Ok(out)
    }
}

impl Default for MdxDocument {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::MdxDocument;

    #[test]
    fn cells_come_back_as_written() {
        let mut document = MdxDocument::new();
        document.add("s1", "c0", 2, "# Hi\n~~~").unwrap();
        document.add("s1", "c1", 3, "x").unwrap();
        assert!(document.add("s1", "c1", 4, "a\n~~~~").is_err());
        let cells = MdxDocument::cells(document.text(), |id| id == "s1").unwrap();
        assert_eq!(
            cells,
            [
                ("s1".into(), "c0".into(), 2, "# Hi\n~~~\n".into()),
                ("s1".into(), "c1".into(), 3, "x\n".into()),
            ]
        );
        assert!(MdxDocument::cells(document.text(), |_| false).is_err());
    }

    #[test]
    fn a_broken_fence_is_refused() {
        for source in ["~~~~mdx", "## s/c0/1", "~~~~", "## s/x/1", "## s/c0/x"] {
            assert!(MdxDocument::cells(source, |_| true).is_err(), "{source}");
        }
    }

    #[test]
    fn script_left_after_rendering_is_refused() {
        assert!(MdxDocument::check_rendered("<p>fine</p>").is_ok());
        assert!(MdxDocument::check_rendered("<IFrame src=x>").is_err());
    }
}
