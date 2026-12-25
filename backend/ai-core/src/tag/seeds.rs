//! What every box starts with: the built-in assistant and the LosOS skills.
//! A file that forgets them comes back to them.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Assistant, Skill, State, TagName};

impl Skill {
    fn seeded(slug: &str, display: &str, prompt: &str) -> Self {
        Skill {
            slug: slug.into(),
            display: display.into(),
            prompt: prompt.into(),
            owner: TagName::Everyone.text().into(),
            builtin: true,
        }
    }

    /// The LosOS skills every box sees. Deliberately few and generic: they
    /// teach the tag its sources.
    #[must_use]
    pub fn predefined() -> Vec<Skill> {
        vec![
            Self::seeded(
                "find",
                "Find where I wrote it",
                "Search the box's files, repositories, mail and chat history before \
anything else, and answer with the tightest set of find it did. For each match, name the \
file or message it was, and quote the line you answered from.",
            ),
            Self::seeded(
                "thread",
                "Summarise this thread",
                "Answer about the ask's own room: say who said what, in one short \
paragraph per person, and keep to what the material carries. If the room's history was \
not in the material, say so instead of guessing.",
            ),
            Self::seeded(
                "catchup",
                "What did I miss",
                "Read what arrived since the person last looked: their unread rooms \
and mail first, then files that changed. Lead with the one thing the person would want \
most, not with the oldest.",
            ),
            Self::seeded(
                "plan",
                "Plan it",
                "Break the ask into steps, one line each, and for each step say which \
of this box's tools would do it. Never act on a step: hand the plan back for the person \
to accept.",
            ),
        ]
    }
}

impl Assistant {
    /// The built-in assistant. It opts into no MCP until someone grants
    /// them, and answers on the box's default model.
    fn builtin() -> Self {
        Assistant {
            slug: TagName::BuiltinSlug.text().into(),
            display: TagName::BuiltinDisplay.text().into(),
            prompt: String::new(),
            clearance: State::default_clearance(),
            owner: TagName::Everyone.text().into(),
            enabled: true,
            minted: false,
            mcps: Vec::new(),
            model: String::new(),
            color: String::new(),
            icon: String::new(),
        }
    }
}

impl State {
    /// A fresh box's state.
    #[must_use]
    pub fn seeded() -> Self {
        State {
            assistants: vec![Assistant::builtin()],
            skills: Skill::predefined(),
            ..State::default()
        }
    }

    /// The state a `tag.json` holds, with the seeds it forgot. No file, or
    /// one that cannot be read, is a fresh box's.
    #[must_use]
    pub fn opened(raw: Option<&str>) -> Self {
        let Some(mut state) = raw.and_then(State::migrated) else {
            return State::seeded();
        };
        if !state.skills.iter().any(|skill| skill.builtin) {
            state.skills.splice(0..0, Skill::predefined());
        }
        let builtin = TagName::BuiltinSlug.text();
        if !state.assistants.iter().any(|known| known.slug == builtin) {
            state.assistants.push(Assistant::builtin());
        }
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_state_carries_the_builtin_and_the_seeds() {
        for raw in [None, Some("not json"), Some("{}")] {
            let state = State::opened(raw);
            let builtin = &state.assistants[0];
            assert_eq!(
                (builtin.slug.as_str(), builtin.display.as_str()),
                ("losos-tag", "LosOS Tag")
            );
            assert_eq!(builtin.clearance, State::default_clearance());
            assert!(builtin.enabled);
            assert!(state.skills.iter().all(|skill| skill.builtin));
            assert_eq!(state.skills, Skill::predefined());
        }
    }

    #[test]
    fn the_seeds_come_in_front_of_a_persons_own_skills() {
        let kept = r#"{"skills":[{"slug":"mine","display":"Mine","prompt":"p","owner":"eva"}]}"#;
        let state = State::opened(Some(kept));
        assert_eq!(state.skills.len(), Skill::predefined().len() + 1);
        assert_eq!(state.skills[0].slug, "find");
        assert_eq!(state.skills.last().unwrap().slug, "mine");
    }
}
