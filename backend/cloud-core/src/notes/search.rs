//! The search through a vault's notes: every line that holds every word.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, losos_fields::Fields)]
#[fields(get)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    path: String,
    /// From 0, in the file.
    line: usize,
    text: String,
}

/// A search under way: the words asked for and what the notes read so far
/// hold, each note's lines beside whether its name matches.
#[derive(Debug, Clone)]
pub struct Search {
    words: Vec<String>,
    found: Vec<(bool, Vec<Hit>)>,
}

impl Search {
    /// A search for `query`, or `None` when it names no word.
    #[must_use]
    pub fn of(query: &str) -> Option<Self> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        (!words.is_empty()).then(|| Search {
            words,
            found: Vec::new(),
        })
    }

    fn holds_every_word(&self, text: &str) -> bool {
        let lower = text.to_lowercase();
        self.words.iter().all(|word| lower.contains(word.as_str()))
    }

    /// Look through the note at `path`.
    pub fn read(&mut self, path: &str, text: &str) {
        let by_name = self.holds_every_word(path);
        let mut hits: Vec<Hit> = text
            .lines()
            .enumerate()
            .filter(|(_, line)| self.holds_every_word(line))
            .map(|(i, line)| Hit {
                path: path.to_owned(),
                line: i,
                text: line.trim().chars().take(240).collect(),
            })
            .collect();
        if by_name && hits.is_empty() {
            hits.push(Hit {
                path: path.to_owned(),
                line: 0,
                text: String::new(),
            });
        }
        if !hits.is_empty() {
            self.found.push((by_name, hits));
        }
    }

    /// At most 60 lines, best first: a note whose name matches, then by how
    /// many lines matched.
    #[must_use]
    pub fn best(mut self) -> Vec<Hit> {
        self.found
            .sort_by(|one, two| two.0.cmp(&one.0).then(two.1.len().cmp(&one.1.len())));
        self.found
            .into_iter()
            .flat_map(|(_, hits)| hits)
            .take(60)
            .collect()
    }
}
