//! What a check reads of a line: the code without its comment, and the
//! ways a value gets into a string.

/// A line of code as the checks look at it.
pub(super) struct Code;

impl Code {
    /// The code of a line without what a comment says.
    pub(super) fn part<'a>(text: &'a str, lang: &str) -> &'a str {
        let trimmed = text.trim_start();
        let marker = match lang {
            "Python" | "Shell" | "Dockerfile" | "Makefile" | "YAML" | "TOML" | "Nix" | "Ruby" => {
                "#"
            }
            _ => "//",
        };
        if trimmed.starts_with(marker) || trimmed.starts_with("/*") || trimmed.starts_with('*') {
            ""
        } else {
            text
        }
    }

    /// `{name}` inside the line: a format placeholder that takes a value.
    pub(super) fn has_placeholder(code: &str, open: char, close: char) -> bool {
        let mut rest = code;
        while let Some(at) = rest.find(open) {
            let after = &rest[at + open.len_utf8()..];
            if let Some(end) = after.find(close) {
                let inside = &after[..end];
                if !inside.is_empty()
                    && inside
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '_' || c == '.' || c == ':')
                    && !inside.starts_with(':')
                {
                    return true;
                }
            }
            rest = after;
        }
        false
    }

    /// A string literal joined to something with `+`.
    pub(super) fn concatenated(code: &str) -> bool {
        code.contains("\" +")
            || code.contains("+ \"")
            || code.contains("' +")
            || code.contains("+ '")
    }
}
