//! What one ask's turn runs with: its assistant, the skills it names, the
//! clearance it reads at and the model it asks.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_visibility::Visibility;
use serde_json::Value;

use super::job::Job;
use super::runner::Runner;
use super::{Assistant, Skill, State, SystemPrompt, TagName};

/// A turn's own setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnSetup {
    pub assistant: Option<Assistant>,
    pub skills: Vec<Skill>,
    /// The material was gathered at this clearance; a tool's own reads are
    /// graded by the same one.
    pub clearance: Visibility,
}

impl TurnSetup {
    /// # Errors
    /// When the ask names a skill the box does not have.
    pub fn of(state: &State, job: &Job) -> Result<Self, String> {
        let assistant = state
            .assistants
            .iter()
            .find(|a| job.assistant.strip_prefix(TagName::Prefix.text()) == Some(a.slug.as_str()))
            .cloned();
        // The route's own shape names the skills beside the hits.
        let named = job.material.as_ref().and_then(|found| found.get("skills"));
        let skills = named
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|slug| {
                let known = state.skills.iter().find(|skill| skill.slug == slug);
                known
                    .cloned()
                    .ok_or_else(|| format!("no such skill: {slug}"))
            })
            .collect::<Result<Vec<Skill>, String>>()?;
        Ok(TurnSetup {
            clearance: state.clearance_of(assistant.as_ref(), &job.person),
            assistant,
            skills,
        })
    }

    /// The system prompt, in the page's language `lang`.
    #[must_use]
    pub fn system_prompt(&self, lang: &str) -> String {
        SystemPrompt {
            assistant: self.assistant.as_ref(),
            skills: &self.skills,
            lang,
        }
        .text()
    }

    /// The assistant's own model, else the box's.
    #[must_use]
    pub fn model(&self, runner: &Runner) -> Option<String> {
        self.assistant
            .as_ref()
            .map(|assistant| assistant.model.trim())
            .filter(|model| !model.is_empty())
            .map(str::to_string)
            .or_else(|| runner.model.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;
    use serde_json::json;

    #[test]
    fn a_turn_takes_the_assistants_own_setup() {
        let mut state = State::seeded();
        state.assistants.push(Assistant {
            model: " gemma3:1b ".into(),
            clearance: Visibility::Public,
            ..Garden::gardener()
        });
        let mut ask = Garden::ask(1, "tag-gardener", "hi");
        ask.material = Some(json!({ "hits": [], "skills": ["plan"] }));
        let runner = Runner {
            model: Some("qwen3.5:2b".into()),
            ..Runner::default()
        };
        let setup = TurnSetup::of(&state, &ask).unwrap();
        assert_eq!(setup.clearance, Visibility::Public);
        assert_eq!(setup.model(&runner).as_deref(), Some("gemma3:1b"));
        assert!(setup
            .system_prompt("en")
            .contains("<skill title=\"Plan it\">"));

        ask.assistant = "tag-losos-tag".into();
        let setup = TurnSetup::of(&state, &ask).unwrap();
        assert_eq!(setup.model(&runner).as_deref(), Some("qwen3.5:2b"));

        ask.material = Some(json!({ "skills": ["dance"] }));
        assert_eq!(
            TurnSetup::of(&state, &ask),
            Err("no such skill: dance".into())
        );
    }
}
