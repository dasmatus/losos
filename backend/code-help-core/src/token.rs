//! One piece of a script or of markup.

/// What a piece is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Word,
    Number,
    /// A text in quotes. An unclosed one goes on to the end of its line.
    Text {
        closed: bool,
    },
    Sign(char),
    /// `=>`.
    Arrow,
    /// What stands between tags.
    Prose,
}

/// Where a piece stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Zone {
    Code,
    /// Inside a text in backquotes.
    Template,
    Tag,
    Prose,
}

/// A piece, and its place in bytes.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(from, to), copy(shape, zone), build)]
pub(crate) struct Token<'a> {
    shape: Shape,
    zone: Zone,
    from: usize,
    to: usize,
    text: &'a str,
}

impl<'a> Token<'a> {
    pub(crate) fn text(&self) -> &'a str {
        self.text
    }

    pub(crate) fn is(&self, sign: char) -> bool {
        self.shape == Shape::Sign(sign)
    }

    pub(crate) fn is_word(&self, word: &str) -> bool {
        self.shape == Shape::Word && self.text == word
    }

    pub(crate) fn is_text(&self) -> bool {
        matches!(self.shape, Shape::Text { .. })
    }

    /// A text without its quotes.
    pub(crate) fn inside(&self) -> &'a str {
        let quote = self.text.chars().next().unwrap_or('"');
        let rest = self.text.strip_prefix(quote).unwrap_or(self.text);
        match self.shape {
            Shape::Text { closed: true } => rest.strip_suffix(quote).unwrap_or(rest),
            _ => rest,
        }
    }

    /// Whether it ends a value, so what follows cannot start one.
    pub(crate) fn ends_value(&self) -> bool {
        match self.shape {
            Shape::Word => !matches!(
                self.text,
                "return"
                    | "typeof"
                    | "case"
                    | "in"
                    | "of"
                    | "new"
                    | "delete"
                    | "void"
                    | "else"
                    | "do"
                    | "await"
                    | "yield"
                    | "default"
                    | "instanceof"
                    | "throw"
            ),
            Shape::Number | Shape::Text { .. } => true,
            Shape::Sign(sign) => matches!(sign, ')' | ']' | '}') || self.is_tag_end(),
            Shape::Arrow | Shape::Prose => false,
        }
    }

    fn is_tag_end(&self) -> bool {
        self.zone == Zone::Tag && self.is('>')
    }
}
