//! Content lines: `NAME;PARAM=value:value`, folded at 75 octets.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// One content line: its name (upper case), parameters (names upper case,
/// quotes taken off) and value.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit(params), build)]
pub struct Line {
    name: String,
    params: Vec<(String, String)>,
    value: String,
}

impl Line {
    #[must_use]
    pub fn parse(line: &str) -> Line {
        // The value starts at the first colon outside quotes.
        let mut quoted = false;
        let split = line
            .find(|letter| {
                quoted ^= letter == '"';
                letter == ':' && !quoted
            })
            .unwrap_or(line.len());
        let value = line.get(split + 1..).unwrap_or("").to_owned();
        let mut quoted = false;
        let mut parts = line[..split].split(|letter| {
            quoted ^= letter == '"';
            letter == ';' && !quoted
        });
        let name = parts.next().unwrap_or_default();
        // A group prefix (`item1.X`) is not ours to read.
        let name = name.rsplit('.').next().unwrap_or(name).to_ascii_uppercase();
        let params = parts
            .filter_map(|part| {
                let (key, value) = part.split_once('=')?;
                Some((
                    key.trim().to_ascii_uppercase(),
                    value.trim().trim_matches('"').to_owned(),
                ))
            })
            .collect();
        Line {
            name,
            params,
            value,
        }
    }

    #[must_use]
    pub fn param(&self, name: &str) -> Option<&str> {
        Line::param_in(&self.params, name)
    }

    pub(super) fn param_in<'a>(params: &'a [(String, String)], name: &str) -> Option<&'a str> {
        params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// The line as text again, unfolded.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = self.name.clone();
        for (key, value) in &self.params {
            out.push(';');
            out.push_str(key);
            out.push('=');
            out.push_str(&Line::param_value(value));
        }
        out.push(':');
        out.push_str(&self.value);
        out
    }

    pub(super) fn set_param(&mut self, name: &str, value: &str) {
        match self.params.iter_mut().find(|(key, _)| key == name) {
            Some(param) => value.clone_into(&mut param.1),
            None => self.params.push((name.to_owned(), value.to_owned())),
        }
    }

    /// Whether the value is this word, whatever its case.
    pub(super) fn says(&self, word: &str) -> bool {
        self.value.trim().eq_ignore_ascii_case(word)
    }

    /// A parameter value, quoted when it holds what would end it.
    pub(super) fn param_value(value: &str) -> String {
        let value: String = value
            .chars()
            .filter(|letter| *letter != '"' && !letter.is_control())
            .collect();
        if value.contains([':', ';', ',']) {
            format!("\"{value}\"")
        } else {
            value
        }
    }

    /// The content lines of an iCalendar text, unfolded.
    #[must_use]
    pub fn unfold(text: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for raw in text.split('\n') {
            let line = raw.strip_suffix('\r').unwrap_or(raw);
            if let Some(more) = line.strip_prefix([' ', '\t']) {
                if let Some(last) = out.last_mut() {
                    last.push_str(more);
                    continue;
                }
            }
            if !line.trim().is_empty() {
                out.push(line.to_owned());
            }
        }
        out
    }

    /// A line folded at 75 octets, never inside a character, with CRLF.
    #[must_use]
    pub fn fold(line: &str) -> String {
        let mut out = String::with_capacity(line.len() + line.len() / 70 * 3 + 2);
        let mut width = 0;
        for letter in line.chars() {
            let octets = letter.len_utf8();
            if width + octets > 75 {
                out.push_str("\r\n ");
                width = 1;
            }
            out.push(letter);
            width += octets;
        }
        out.push_str("\r\n");
        out
    }

    /// The lines as the text of a file.
    pub(super) fn join(lines: &[String]) -> String {
        lines.iter().map(|line| Line::fold(line)).collect()
    }
}
