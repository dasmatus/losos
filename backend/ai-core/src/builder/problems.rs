//! The mistakes a small model makes most in a widget, found by reading it.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_widget::WidgetFile;

/// Reads a widget for mistakes that can be seen without running it.
pub struct Mistakes;

impl Mistakes {
    /// Each mistake as a sentence the model is told: an element looked up by
    /// an id no file declares, a `losos` member the frame does not have, and
    /// a call to `document.resize`.
    #[must_use]
    pub fn of(files: &[WidgetFile]) -> Vec<String> {
        let all: String = files
            .iter()
            .map(|file| file.content().as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let mut found = Vec::new();
        let mut seen = Vec::new();
        Self::missing_ids(&all, &mut found, &mut seen);
        Self::missing_members(&all, &mut found, &mut seen);
        if all.contains("document.resize(") {
            found.push("document.resize() does not exist. Call losos.resize() instead.".into());
        }
        found
    }

    fn missing_ids(all: &str, found: &mut Vec<String>, seen: &mut Vec<String>) {
        for id in Self::quoted_after(all, "getElementById(") {
            let declared = ["id=\"", "id='", ".id = \"", ".id = '", ".id=\"", ".id='"]
                .iter()
                .any(|start| all.contains(&format!("{start}{id}{}", &start[start.len() - 1..])));
            if !declared && !seen.contains(&id) {
                found.push(format!(
                    "The script calls document.getElementById(\"{id}\"), but no element has id=\"{id}\". Give the element it means that id, or look up an id the markup has."
                ));
                seen.push(id);
            }
        }
    }

    fn missing_members(all: &str, found: &mut Vec<String>, seen: &mut Vec<String>) {
        let mut rest = all;
        while let Some(at) = rest.find("losos.") {
            let before = rest[..at].chars().next_back();
            let after = &rest[at + "losos.".len()..];
            let member: String = after
                .chars()
                .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
                .collect();
            let word = before.is_none_or(|letter| {
                !(letter.is_ascii_alphanumeric() || matches!(letter, '_' | '.' | '-'))
            });
            if word && !member.is_empty() && !Self::is_member(&member) && !seen.contains(&member) {
                found.push(format!(
                    "The script uses losos.{member}, which does not exist. The losos object has only metric, lang and resize."
                ));
                seen.push(member);
            }
            rest = after;
        }
    }

    /// What the frame's `losos` object has
    /// (`admin-ui/app/public/widget-frame/`).
    fn is_member(name: &str) -> bool {
        matches!(
            name,
            "metric" | "lang" | "resize" | "theme" | "onTheme" | "files" | "file" | "asset"
        )
    }

    /// The string literals right after each `marker`: `getElementById("x")`
    /// and `getElementById('x')` give `x`.
    fn quoted_after(text: &str, marker: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = text;
        while let Some(at) = rest.find(marker) {
            rest = &rest[at + marker.len()..];
            let Some(quote) = rest
                .chars()
                .next()
                .filter(|mark| *mark == '"' || *mark == '\'')
            else {
                continue;
            };
            if let Some(end) = rest[1..].find(quote) {
                let id = &rest[1..=end];
                if !id.is_empty() && !id.contains(char::is_whitespace) {
                    out.push(id.to_string());
                }
            }
        }
        out
    }
}
