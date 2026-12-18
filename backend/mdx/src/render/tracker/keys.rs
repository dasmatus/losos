//! The small pieces `<Issue>` and `<Board>` are written with: issue and
//! project keys, the states a board names, the query of its link, and the
//! words of the links.

use std::fmt::Write;

/// The words the two links are written with.
#[derive(Clone, Copy)]
pub(super) enum Word {
    Issue,
    Issues,
}

impl Word {
    pub(super) fn of(self, lang: &str) -> &'static str {
        match (self, lang) {
            (Word::Issue, "sk") => "Úloha",
            (Word::Issues, "sk") => "Úlohy",
            (Word::Issue, _) => "Issue",
            (Word::Issues, _) => "Issues",
        }
    }
}

/// A query string, each value percent-encoded.
pub(super) struct Query(pub(super) String);

impl Query {
    pub(super) fn push(&mut self, key: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        self.0.push(if self.0.is_empty() { '?' } else { '&' });
        self.0.push_str(key);
        self.0.push('=');
        for byte in value.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b',') {
                self.0.push(char::from(byte));
            } else {
                let _ = write!(self.0, "%{byte:02X}");
            }
        }
    }
}

/// What `state` names, as the tracker's categories.
pub(super) struct States<'s>(pub(super) &'s str);

impl States<'_> {
    pub(super) fn categories(&self) -> String {
        let mut out: Vec<&str> = Vec::new();
        for word in self.0.split(',').map(str::trim) {
            let add = match word {
                "open" => vec!["active"],
                "closed" => vec!["done", "canceled"],
                "backlog" | "unstarted" | "started" | "done" | "canceled" | "active" => {
                    vec![word]
                }
                _ => Vec::new(),
            };
            for category in add {
                if !out.contains(&category) {
                    out.push(category);
                }
            }
        }
        out.join(",")
    }
}

/// An issue's key (`LOS-12`), or a project's (`LOS`) without the number.
pub(super) struct Key<'k>(pub(super) &'k str);

impl Key<'_> {
    pub(super) fn project(&self) -> Option<String> {
        let key = self.0.trim().to_ascii_uppercase();
        let ok = (2..=6).contains(&key.len())
            && key.starts_with(|first: char| first.is_ascii_uppercase())
            && key
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit());
        ok.then_some(key)
    }

    pub(super) fn issue(&self) -> Option<String> {
        let (project, number) = self.0.trim().rsplit_once('-')?;
        let project = Key(project).project()?;
        let ok = !number.is_empty()
            && number.len() <= 9
            && number.bytes().all(|byte| byte.is_ascii_digit());
        let nonzero = !number.trim_start_matches('0').is_empty();
        (ok && nonzero).then(|| format!("{project}-{number}"))
    }
}
