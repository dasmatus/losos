//! What a component's prop may hold, and the check of a value against it.

/// What a prop may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    /// Any text, written out escaped.
    Text,
    /// One of these words.
    Choice(&'static [&'static str]),
    /// A link: http, https, mailto, or a path the resolver takes.
    Url,
    /// A picture or other file, resolved like a Markdown image.
    File,
    /// Present or not, with no value (`<Details open>`).
    Flag,
    /// A whole number from 1 to 1000 (a cell's span).
    Number,
    /// A date, `YYYY-MM-DD`.
    Date,
}

impl Prop {
    /// Whether `value` is one this prop takes. Flags take none.
    #[must_use]
    pub fn accepts(self, value: &str) -> bool {
        match self {
            Prop::Text | Prop::Url | Prop::File => true,
            Prop::Choice(words) => words.contains(&value),
            Prop::Flag => false,
            Prop::Number => {
                value.len() <= 4
                    && value.bytes().all(|b| b.is_ascii_digit())
                    && value.parse::<u32>().is_ok_and(|n| (1..=1000).contains(&n))
            }
            Prop::Date => {
                let b = value.as_bytes();
                b.len() == 10
                    && b[4] == b'-'
                    && b[7] == b'-'
                    && b.iter()
                        .enumerate()
                        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
            }
        }
    }
}
