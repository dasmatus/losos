//! What stands between `${{` and `}}` in a workflow, and in an `if:`.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::ops::Range;

use losos_ci_core::expr::Scope;
use losos_editor_core::{Offer, Sort};
use serde_json::Map;

use crate::{
    entry::{Entry, Role, Step},
    names::Names,
    schema::{Member, Schema},
};

/// The names of one place in a workflow.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Expression<'a> {
    schema: &'a Schema,
    names: &'a Names,
    path: &'a [Step],
}

impl Expression<'_> {
    /// The expressions of an entry, as stretches of its text.
    pub(crate) fn parts(entry: &Entry) -> Vec<Range<usize>> {
        let text = entry.text();
        let mut parts = Vec::new();
        let mut from = 0;
        while let Some(start) = text[from..].find("${{") {
            let start = from + start + 3;
            let length = text[start..].find("}}");
            let end = length.map_or(text.len(), |length| start + length);
            parts.push(start..end);
            from = end;
        }
        let condition = entry.path().last() == Some(&Step::key("if"));
        if parts.is_empty() && condition && !matches!(entry.role(), Role::Key) {
            parts.push(0..text.len());
        }
        parts
    }

    /// The word before a place in an expression, and the names before its dots.
    fn chain(before: &str) -> (Vec<&str>, &str) {
        let part = |letter: char| letter.is_alphanumeric() || "_-.".contains(letter);
        let from = before.trim_end_matches(part).len();
        // Within quotes is text, not names.
        if before[..from].matches('\'').count() % 2 == 1 {
            return (Vec::from([""]), "");
        }
        let mut names: Vec<&str> = before[from..].split('.').collect();
        let word = names.pop().unwrap_or_default();
        (names, word)
    }

    /// What fits after the text of an expression, and how many bytes of it
    /// that replaces.
    pub(crate) fn offers(&self, before: &str) -> (usize, Vec<Offer>) {
        let (names, word) = Self::chain(before);
        (word.len(), self.known(&names))
    }

    fn known(&self, names: &[&str]) -> Vec<Offer> {
        let own = |names: Vec<String>| -> Vec<Offer> {
            names
                .iter()
                .map(|name| Offer::plain(name, Sort::Own))
                .collect()
        };
        let job = Names::job(self.path).unwrap_or_default();
        match names {
            [] => {
                let mut offers = self.members("contexts", Sort::Given);
                offers.extend(self.members("functions", Sort::Function));
                offers
            }
            ["matrix"] => own(self.names.matrix(job)),
            ["env"] => own(self.names.variables(self.path)),
            ["needs"] => own(self.needs(job)),
            ["steps"] => {
                let steps = self.names.steps(job).into_iter();
                own(steps.map(|(_, id)| id).collect())
            }
            ["needs", _] => self.members("Need", Sort::Property),
            ["steps", _] => self.members("StepResult", Sort::Property),
            ["needs", need, "outputs"] => {
                own(self.names.keys(&["jobs", need, "outputs"].map(Step::key)))
            }
            ["steps", id, "outputs"] => own(self.outputs(job, id)),
            [context] => {
                let says = self.schema.member("contexts", context);
                says.map_or_default(|member| self.members(member.says(), Sort::Property))
            }
            _ => Vec::new(),
        }
    }

    /// The jobs a job waits for.
    fn needs(&self, job: &[Step]) -> Vec<String> {
        let mut place = job.to_vec();
        place.push(Step::key("needs"));
        let entries = self.names.entries().iter();
        let needs = entries.filter(|entry| !entry.is_key() && entry.path().starts_with(&place));
        needs.map(|entry| entry.text().clone()).collect()
    }

    /// What a step hands on, as far as its action says.
    fn outputs(&self, job: &[Step], id: &str) -> Vec<String> {
        let steps = self.names.steps(job);
        let step = steps.iter().find(|(_, name)| name == id);
        let action = step.and_then(|(step, _)| self.names.action(step));
        let outputs = action.and_then(|action| self.schema.choices(&format!("outputs:{action}")));
        outputs.unwrap_or_default()
    }

    fn members(&self, mapping: &str, sort: Sort) -> Vec<Offer> {
        let members = self.schema.members(mapping).unwrap_or_default();
        let members = members.into_iter().filter(Member::is_offered);
        let offers = members.map(|member| {
            let name = member.name().clone();
            let empty = if member.says() == "()" {
                "()"
            } else {
                "(${1})"
            };
            Offer::build()
                .snippet(if sort == Sort::Function {
                    name.clone() + empty
                } else {
                    name.clone()
                })
                .name(name)
                .sort(sort)
                .shape(member.shape())
                .about(Some(member.about().clone()))
                .done()
        });
        offers.collect()
    }

    /// What a word of an expression is; `before` ends where the word does.
    pub(crate) fn member(&self, before: &str) -> Option<Member> {
        let (names, word) = Self::chain(before);
        let mapping = match names.as_slice() {
            [] => {
                let context = self.schema.member("contexts", word);
                return context.or_else(|| self.schema.member("functions", word));
            }
            ["needs", _] => "Need".to_string(),
            ["steps", _] => "StepResult".to_string(),
            [context] => self.schema.member("contexts", context)?.says().clone(),
            _ => return None,
        };
        self.schema.member(&mapping, word)
    }

    /// Whether Mesh CI can read an expression, or the function it does not
    /// know. Nothing has a value yet, so what a value has to be is not held
    /// against it.
    pub(crate) fn flaw(written: &str) -> Option<(&'static str, Option<String>)> {
        let contexts = Map::new();
        let why = Scope::new(&contexts).evaluate(written).err()?;
        if why.starts_with("fromJSON") || why.starts_with("format") {
            return None;
        }
        let function = why.strip_prefix("there is no function ");
        Some(match function {
            Some(name) => ("function", Some(name.to_string())),
            None => ("expression", None),
        })
    }
}
