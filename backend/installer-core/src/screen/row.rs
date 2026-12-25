//! One row of the panel, and the Plymouth messages that carry the rows.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// One row of the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    /// The panel's headline, in the accent colour.
    Head(String),
    /// Something to read off the screen: bold.
    Strong(String),
    /// A warning headline, in yellow.
    Warn(String),
    /// Secondary text.
    Muted(String),
    /// Plain text.
    Plain(String),
    /// The step running now, which the theme pulses.
    Current(String),
    /// An empty row.
    Gap,
}

impl Row {
    fn encode(&self) -> String {
        let (style, text) = match self {
            Row::Head(text) => ('#', text),
            Row::Strong(text) => ('@', text),
            Row::Warn(text) => ('!', text),
            Row::Muted(text) => ('~', text),
            Row::Plain(text) => (' ', text),
            Row::Current(text) => ('>', text),
            Row::Gap => return String::new(),
        };
        // `|` separates rows, so none may appear inside one.
        format!("{style}{}", text.replace('|', "/"))
    }

    /// The longest part of a status one Plymouth message carries. The
    /// protocol takes at most 254 bytes after its own framing; this leaves
    /// room for the `losos+:` prefix.
    fn part_bytes() -> usize {
        200
    }

    /// The rows as the Plymouth messages that carry them: `losos+:` for each
    /// part but the last, `losos:` for the last, which the theme draws.
    #[must_use]
    pub fn messages(rows: &[Row]) -> Vec<String> {
        let text = rows.iter().map(Row::encode).collect::<Vec<_>>().join("|");
        let mut parts = Vec::new();
        let mut rest = text.as_str();
        while rest.len() > Self::part_bytes() {
            let mut cut = Self::part_bytes();
            while !rest.is_char_boundary(cut) {
                cut -= 1;
            }
            parts.push(format!("losos+:{}", &rest[..cut]));
            rest = &rest[cut..];
        }
        parts.push(format!("losos:{rest}"));
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::Row;
    use alloc::string::{String, ToString};
    use alloc::vec;
    use alloc::vec::Vec;

    #[test]
    fn rows_encode_with_their_style_and_no_stray_separator() {
        let msgs = Row::messages(&[
            Row::Head("A".into()),
            Row::Gap,
            Row::Current("B|C".into()),
            Row::Plain("D".into()),
        ]);
        assert_eq!(msgs, vec!["losos:#A||>B/C| D".to_string()]);
    }

    #[test]
    fn a_long_status_goes_in_parts_cut_on_character_boundaries() {
        let rows: Vec<Row> = (0..40).map(|_| Row::Plain("✓  step".into())).collect();
        let msgs = Row::messages(&rows);
        assert!(msgs.len() > 1);
        let (last, parts) = msgs.split_last().unwrap();
        assert!(last.starts_with("losos:"));
        let mut joined = String::new();
        for part in parts {
            let body = part.strip_prefix("losos+:").expect("a part");
            assert!(body.len() <= Row::part_bytes());
            joined.push_str(body);
        }
        joined.push_str(last.strip_prefix("losos:").unwrap());
        assert_eq!(
            joined,
            rows.iter().map(Row::encode).collect::<Vec<_>>().join("|")
        );
    }
}
