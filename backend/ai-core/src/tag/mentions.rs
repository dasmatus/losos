//! Whom a message reaches: the assistants its `@handles` or its
//! `m.mentions` name.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::{Assistant, MatrixUser, State, TagName};

impl State {
    /// The enabled assistants a room's text or its named users reach, each
    /// once, the named users first.
    #[must_use]
    pub fn reached(&self, text: &str, named_users: &[String]) -> Vec<&Assistant> {
        let named = named_users
            .iter()
            .filter_map(|user| MatrixUser(user).localpart())
            .filter_map(|name| {
                self.assistants
                    .iter()
                    .find(|one| Self::prefixed(&one.slug) == name)
            });
        let handles = Self::handles(text);
        let typed = handles.iter().flat_map(|word| {
            self.assistants
                .iter()
                .filter(move |one| one.answers_to(word))
        });
        let mut reached: Vec<&Assistant> = Vec::new();
        for assistant in named.chain(typed) {
            let known = reached.iter().any(|one| one.slug == assistant.slug);
            if assistant.enabled && !known {
                reached.push(assistant);
            }
        }
        reached
    }

    fn prefixed(slug: &str) -> String {
        format!("{}{slug}", TagName::Prefix.text())
    }

    /// The words of `text` that open with `@`, without it.
    fn handles(text: &str) -> Vec<&str> {
        let ends = |c: char| !(c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | '-'));
        text.split(ends)
            .filter_map(|word| word.strip_prefix('@'))
            .filter(|handle| !handle.is_empty())
            .collect()
    }
}

impl Assistant {
    /// Whether the handle `word` names it: the slug, the display with its
    /// spaces removed, or the built-in's plain `@LosOS`, in any case.
    fn answers_to(&self, word: &str) -> bool {
        let word = word.to_lowercase();
        if word == State::prefixed(&self.slug) || word == self.slug.to_lowercase() {
            return true;
        }
        let display: String = self
            .display
            .to_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        word == display
            || (self.slug == TagName::BuiltinSlug.text() && word == TagName::BuiltinHandle.text())
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;

    fn slugs(state: &State, text: &str, users: &[&str]) -> Vec<String> {
        let users: Vec<String> = users.iter().map(|user| String::from(*user)).collect();
        let reached = state.reached(text, &users);
        reached.iter().map(|one| one.slug.clone()).collect()
    }

    #[test]
    fn mentions_reach_the_builtin_and_the_slugs() {
        let mut state = State::seeded();
        state.assistants.push(Garden::gardener());
        state.assistants.push(Assistant {
            enabled: false,
            slug: "sleepy".into(),
            ..Garden::gardener()
        });
        assert_eq!(
            slugs(&state, "ask @LosOS and @gardener please", &[]),
            ["losos-tag", "gardener"]
        );
        assert_eq!(
            slugs(&state, "", &["@tag-gardener:box.local:8448"]),
            ["gardener"]
        );
        assert_eq!(state.reached("wake @sleepy up", &[]), [] as [&Assistant; 0]);
        assert_eq!(state.reached("no handles here", &[]), [] as [&Assistant; 0]);
        // Named and typed is still once, and the named one comes first.
        let user = "@tag-gardener:box.local";
        assert_eq!(
            slugs(&state, "@losos @gardener", &[user]),
            ["gardener", "losos-tag"]
        );
    }

    #[test]
    fn the_display_names_the_handle_too() {
        let state = State::seeded();
        assert_eq!(slugs(&state, "hey @LosOSTag", &[]), ["losos-tag"]);
        assert_eq!(slugs(&state, "hey @Tag-LosOS-tag", &[]), ["losos-tag"]);
    }
}
