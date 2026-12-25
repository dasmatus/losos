//! What the Tag screen and the model's read-only tools are shown of the
//! state: a person their own and everyone's, an administrator all of it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_visibility::Visibility;
use serde_json::{json, Value};

use super::job::Job;
use super::{Assistant, Conversation, Skill, State, TagName};

/// Who looks.
struct Viewer<'a> {
    person: &'a str,
    admin: bool,
}

impl Viewer<'_> {
    fn sees(&self, owner: &str) -> bool {
        self.admin || owner == self.person || owner == TagName::Everyone.text()
    }

    fn asked(&self, person: &str) -> bool {
        self.admin || person == self.person
    }
}

impl State {
    /// The Tag screen: what it edits, with the asks and the conversations
    /// out of the same file.
    #[must_use]
    pub fn view(&self, person: &str, admin: bool) -> Value {
        let viewer = Viewer { person, admin };
        let areas = self.areas.iter().filter(|area| viewer.sees(&area.owner));
        let assistants = self.assistants.iter().filter(|a| viewer.sees(&a.owner));
        let skills = self.skills.iter().filter(|skill| viewer.sees(&skill.owner));
        let jobs = self.jobs.iter().filter(|job| viewer.asked(&job.person));
        let conversations = self.conversations.iter();
        json!({
            "levels": Visibility::all(),
            "areas": areas.collect::<Vec<_>>(),
            "assistants": assistants.map(Assistant::view).collect::<Vec<_>>(),
            "skills": skills.map(Skill::view).collect::<Vec<_>>(),
            "clearance": self.clearance_of(None, person),
            "jobs": jobs.map(Job::view).collect::<Vec<_>>(),
            "conversations": conversations
                .filter(|one| viewer.asked(&one.person))
                .map(Conversation::view)
                .collect::<Vec<_>>(),
        })
    }

    /// The person's own view cut to the setup: no conversations, no asks.
    #[must_use]
    pub fn config_text(&self, person: &str) -> String {
        let view = self.view(person, false);
        let assistants = view["assistants"].as_array().map_or_default(|list| {
            list.iter()
                .map(|one| {
                    json!({
                        "slug": one["slug"], "display": one["display"],
                        "clearance": one["clearance"], "enabled": one["enabled"],
                        "mcps": one["mcps"],
                    })
                })
                .collect::<Vec<_>>()
        });
        json!({ "assistants": assistants, "clearance": view["clearance"] }).to_string()
    }

    /// The skills the person may name, as text. They are prose: listing
    /// them is the whole exposure, and none is a tool to call.
    #[must_use]
    pub fn skills_text(&self, person: &str) -> String {
        let view = self.view(person, false);
        json!({ "skills": view["skills"] }).to_string()
    }
}

impl Assistant {
    fn view(&self) -> Value {
        json!({
            "slug": self.slug, "display": self.display, "prompt": self.prompt,
            "clearance": self.clearance, "owner": self.owner, "enabled": self.enabled,
            "model": self.model, "color": self.color, "icon": self.icon, "mcps": self.mcps,
        })
    }
}

impl Skill {
    fn view(&self) -> Value {
        json!({
            "slug": self.slug, "display": self.display, "prompt": self.prompt,
            "owner": self.owner, "builtin": self.builtin,
        })
    }
}

impl Job {
    fn view(&self) -> Value {
        json!({
            "id": self.id, "origin": self.origin, "person": self.person,
            "assistant": self.assistant, "room": self.room,
            "question": self.question, "state": self.state,
            "answer": self.answer, "error": self.error, "handoffs": self.handoffs,
        })
    }
}

impl Conversation {
    fn view(&self) -> Value {
        json!({
            "id": self.id, "person": self.person, "assistant": self.assistant,
            "room": self.room, "question": self.question,
            "answer": self.answer, "handoffs": self.handoffs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;

    #[test]
    fn a_person_sees_their_own_and_everyones() {
        let mut state = State::seeded();
        state.assistants.push(Garden::gardener());
        state.areas = alloc::vec![Garden::area("git", "eva/x", Visibility::Private)];
        let ask = Garden::ask(1, "tag-gardener", "hi");
        state.archive(ask.id.clone(), &ask, "hello");
        state.jobs.push(ask);
        let count = |view: &Value, list: &str| view[list].as_array().unwrap().len();
        for (person, admin, own) in [("eva", false, 1), ("jan", false, 0), ("jan", true, 1)] {
            let view = state.view(person, admin);
            assert_eq!(count(&view, "assistants"), 1 + own, "{person}");
            for list in ["areas", "jobs", "conversations"] {
                assert_eq!(count(&view, list), own, "{person} {list}");
            }
            assert_eq!(count(&view, "skills"), 4);
        }
        let config = state.config_text("eva");
        assert!(config.contains("Gardener") && !config.contains("hello"));
        assert!(state.skills_text("eva").contains("Find where I wrote it"));
    }
}
