//! The head of a skill's file.

use alloc::string::String;

use crate::Text;

/// The two keys of a skill's YAML frontmatter the store shows.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Frontmatter {
    name: String,
    description: String,
}

impl Frontmatter {
    /// YAML frontmatter, one line per key, quoted or bare. A fold marker (`>-`)
    /// is left to the fallback sentence rather than guessed at.
    #[must_use]
    pub fn read(body: &str) -> Option<Self> {
        let text = body.trim_start_matches('\u{feff}');
        let rest = text.strip_prefix("---\n")?;
        let (front, _) = rest.split_once("\n---")?;
        let mut name = None;
        let mut description = None;
        for line in front.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let value = Self::unquoted(value.trim());
            match key.trim() {
                "name" => name = Text::clean(value, 80),
                "description" => description = Text::clean(value, 600),
                _ => {}
            }
        }
        Some(Self {
            name: name?,
            description: description?,
        })
    }

    fn unquoted(value: &str) -> &str {
        ['"', '\'']
            .into_iter()
            .find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote))
            .unwrap_or(value)
    }
}
