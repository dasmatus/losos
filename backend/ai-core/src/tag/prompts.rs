//! The two prompts of one ask, the system prompt beside them. The box's own model reads all that was found.
//! The mesh's head is another machine, so its prompt holds only what people
//! wrote or areas graded public, and an answer keeps what it was made from
//! when another assistant takes it as its question.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use losos_visibility::Visibility;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::handoff::RoomTalk;
use super::job::Job;
use super::ring::Speakers;
use super::small_talk::SmallTalk;

/// What an answer was made from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MadeFrom {
    /// Only what the mesh's head may read too.
    Public,
    /// Graded material, a tool's answer, or something nobody graded.
    #[default]
    Guarded,
}

impl Job {
    /// Whether the question may be asked of another machine: a person's own
    /// words, or an answer handed on that was made from public data alone.
    #[must_use]
    pub fn may_leave_the_box(&self) -> bool {
        self.handoffs() == 0 || self.question_from() == Some(MadeFrom::Public)
    }
}

/// An ask's prompts.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub struct Prompts {
    /// What the box's model is told first, in a message of its own: a small
    /// model takes rules inside the question for something to answer.
    system: String,
    /// The material and the question.
    local: String,
    /// `None` when even the question has to stay on the box.
    mesh: Option<String>,
    /// Whether the box's model reads more than the question.
    has_material: bool,
    /// Whether the question is only a greeting, answered with no material
    /// and no tools.
    small_talk: bool,
    /// Whether the mesh's head would read all that the box's model reads.
    all_public: bool,
}

impl Prompts {
    #[must_use]
    pub fn of(talk: &RoomTalk<'_>, job: &Job, system: &str, clearance: Visibility) -> Self {
        if SmallTalk::is(job.question()) {
            return Self::greeting(job, system);
        }
        let room = job.room().as_deref();
        let hits = Self::hits(job);
        let found = talk.with(room, clearance, Speakers::All, Self::material(&hits));
        // An assistant's own words in a room may come from anything it once
        // read there, so neither they nor a search's hits among them leave.
        let shared = if clearance == Visibility::Public {
            let graded: Vec<&Value> = hits
                .iter()
                .filter(|hit| hit["source"] != "chat")
                .copied()
                .collect();
            talk.with(room, clearance, Speakers::People, Self::material(&graded))
        } else {
            String::new()
        };
        let mesh = job
            .may_leave_the_box()
            .then(|| format!("{system}\n\n{}", Self::join(&shared, job.question())));
        Prompts {
            has_material: !found.trim().is_empty(),
            small_talk: false,
            all_public: mesh.is_some() && shared == found,
            system: system.into(),
            local: Self::join(&found, job.question()),
            mesh,
        }
    }

    fn greeting(job: &Job, system: &str) -> Self {
        let question = job.question().clone();
        let mesh = job
            .may_leave_the_box()
            .then(|| format!("{system}\n\n{question}"));
        Prompts {
            has_material: false,
            small_talk: true,
            all_public: mesh.is_some(),
            system: system.into(),
            local: question,
            mesh,
        }
    }

    /// What the box's own answer was made from.
    #[must_use]
    pub fn made_from(&self, used_tools: bool) -> MadeFrom {
        if !used_tools && self.all_public {
            MadeFrom::Public
        } else {
            MadeFrom::Guarded
        }
    }

    /// The hits the ask's search gathered, alone or beside the skills.
    fn hits(job: &Job) -> Vec<&Value> {
        let gathered = job.material().as_ref();
        gathered
            .map(|found| found.get("hits").unwrap_or(found))
            .and_then(Value::as_array)
            .map_or_default(|hits| hits.iter().collect())
    }

    fn material(hits: &[&Value]) -> String {
        let texts: Vec<String> = hits
            .iter()
            .map(|hit| {
                let path = hit["path"].as_str().unwrap_or("");
                let lines = hit["snippet"].as_array().map_or_default(|lines| {
                    lines
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join("")
                });
                format!("{path}\n{lines}")
            })
            .collect();
        texts.join("\n\n")
    }

    fn join(material: &str, question: &str) -> String {
        format!("<material>{material}</material>\n\nQuestion: {question}")
    }
}

#[cfg(test)]
mod tests;
