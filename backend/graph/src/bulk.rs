//! How much of a request's text there is to parse. The parser takes some 200
//! bytes of memory for each byte outside a string, so that part is bounded
//! before it runs. It bounds the validation too, which compares each argument
//! of a repeated field with every other. A string costs only its length,
//! however long it is.

/// Measures the text of a document without parsing it.
pub(crate) struct Bulk;

/// How much text outside its strings one document may have.
enum Limit {
    Bytes = 64 << 10,
}

impl Bulk {
    /// Whether the parser should not be handed `text`.
    pub(crate) fn too_much(text: &str) -> bool {
        Self::outside_strings(text) > Limit::Bytes as usize
    }

    /// The bytes outside string literals, the quotes and the comments counted.
    fn outside_strings(text: &str) -> usize {
        let mut rest = text;
        let mut outside = 0;
        while let Some(at) = rest.find(['"', '#']) {
            outside += at + 1;
            let from = &rest[at..];
            let after = if from.starts_with('#') {
                let line = from.find(['\n', '\r']).unwrap_or(from.len());
                outside += line;
                &from[line..]
            } else if let Some(block) = from.strip_prefix("\"\"\"") {
                Self::past_block(block)
            } else {
                Self::past_line(&from[1..])
            };
            rest = after;
        }
        outside + rest.len()
    }

    /// What follows a `"""` string: `\"""` does not end it.
    fn past_block(text: &str) -> &str {
        let mut rest = text;
        while let Some(at) = rest.find("\"\"\"") {
            let escaped = rest[..at].ends_with('\\');
            rest = &rest[at + 3..];
            if !escaped {
                return rest;
            }
        }
        ""
    }

    /// What follows a `"` string, which ends on its line at the latest.
    fn past_line(text: &str) -> &str {
        let mut escaped = false;
        for (at, letter) in text.char_indices() {
            match letter {
                '"' if !escaped => return &text[at + 1..],
                '\n' | '\r' => return &text[at..],
                _ => escaped = letter == '\\' && !escaped,
            }
        }
        ""
    }
}
