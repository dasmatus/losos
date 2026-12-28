//! What the box would not take, though it is YAML.

use alloc::{collections::BTreeSet, format, string::String, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Flaw, Language};

use super::YamlFile;
use crate::{
    entry::{Entry, Path, Role, Step},
    expression::Expression,
    kind::Kind,
    schema::Mark,
    types::Type,
};

/// Holds each key and value to what may stand there.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Checks<'a> {
    file: &'a YamlFile,
    flaws: Vec<Flaw>,
}

impl Checks<'_> {
    pub(super) fn all(mut self) -> Vec<Flaw> {
        self.header();
        let mut places: BTreeSet<Vec<String>> = BTreeSet::new();
        for entry in self.file.names.entries() {
            if entry.is_key() {
                self.key(entry);
                if places.insert(Self::spelled(entry.place())) {
                    self.missing(entry);
                }
            } else {
                self.value(entry);
                self.expressions(entry);
            }
        }
        if self.file.kind == Kind::Workflow {
            self.workflow();
        }
        self.flaws
    }

    fn spelled(path: &[Step]) -> Vec<String> {
        path.iter().map(|step| format!("{step:?}")).collect()
    }

    pub(super) fn say(&mut self, range: &Range<usize>, key: &str, name: Option<String>) {
        let range = self.file.place().range(range.start, range.end);
        let holes = name.map(|name| Vec::from([("name", name)]));
        let key = format!("yamlHelp.flaw.{key}");
        self.flaws
            .push(Flaw::warning(range, &key, holes.unwrap_or_default()));
    }

    /// cloud-init reads nothing of a file without its first line.
    fn header(&mut self) {
        let first = self.file.text.lines().next().unwrap_or_default();
        if self.file.kind == Kind::CloudInit && first.trim_end() != "#cloud-config" {
            self.say(&(0..first.len().max(1)), "header", None);
        }
    }

    fn key(&mut self, entry: &Entry) {
        let types = self.file.types(entry.place());
        let open = |one: &Type| matches!(one, Type::Any | Type::Own(_));
        if types.is_empty() || types.iter().any(open) || entry.text() == "<<" {
            return;
        }
        let mappings = types.iter().filter_map(|one| match one {
            Type::Named(name) if self.file.schema.members(name).is_some() => Some(name),
            _ => None,
        });
        let mappings: Vec<_> = mappings.collect();
        let mut known = mappings.iter();
        let known = known.find_map(|name| self.file.schema.member(name, entry.text()));
        let name = Some(entry.text().clone());
        match known.map(|member| member.mark()) {
            Some(Mark::Refused) => self.say(entry.range(), "refused", name),
            Some(_) => {}
            None if !mappings.is_empty() => self.say(entry.range(), "key", name),
            None => {
                let list = types.iter().any(|one| matches!(one, Type::List(_)));
                self.say(entry.range(), if list { "list" } else { "single" }, None);
            }
        }
    }

    /// The keys a mapping has to have, said once on the name above it.
    fn missing(&mut self, first: &Entry) {
        let there = self.file.names.keys(first.place());
        let types = self.file.types(first.place());
        let [Type::Named(mapping)] = types.as_slice() else {
            return;
        };
        if there.iter().any(|name| name == "<<") {
            return;
        }
        let members = self.file.schema.members(mapping).unwrap_or_default();
        let needed = members
            .iter()
            .filter(|member| member.mark() == Mark::Required);
        let entries = self.file.names.entries();
        let above = entries.iter().find(|entry| {
            entry.is_key() && !first.place().is_empty() && entry.path().as_slice() == first.place()
        });
        let at = above.unwrap_or(first).range();
        for member in needed.filter(|member| !there.contains(member.name())) {
            self.say(at, "missing", Some(member.name().clone()));
        }
    }

    fn value(&mut self, entry: &Entry) {
        let types = self.file.types(entry.path());
        let text = entry.text().as_str();
        // What an expression or a variable gives is not known here.
        let open = |one: &Type| matches!(one, Type::Any | Type::Text);
        let given = text.contains("${") || matches!(text, "" | "~" | "null");
        if types.is_empty() || given || entry.role() == Role::Block || types.iter().any(open) {
            return;
        }
        if types.iter().any(|one| self.file.takes(one, text)) {
            return;
        }
        let choices: Vec<String> = types
            .iter()
            .flat_map(|one| self.file.choices(one))
            .collect();
        let has = |wanted: fn(&Type) -> bool| types.iter().any(wanted);
        if has(|one| matches!(one, Type::Reference(_))) {
            self.say(
                entry.range(),
                "reference",
                Some(YamlFile::referred(text).into()),
            );
        } else if !choices.is_empty() {
            self.say(entry.range(), "choice", Some(choices.join(", ")));
        } else if has(|one| *one == Type::Number) {
            self.say(entry.range(), "number", None);
        } else if has(|one| *one == Type::Truth) {
            self.say(entry.range(), "boolean", None);
        } else {
            let list = has(|one| matches!(one, Type::List(_)));
            self.say(entry.range(), if list { "list" } else { "mapping" }, None);
        }
    }

    fn expressions(&mut self, entry: &Entry) {
        // The text of a value over several lines is not the file's, letter
        // for letter, so the whole value is marked.
        let whole = self.file.text.get(entry.range().clone()) != Some(entry.text().as_str());
        if self.file.kind != Kind::Workflow {
            return;
        }
        for part in Expression::parts(entry) {
            let written = &entry.text()[part.clone()];
            let from = entry.range().start;
            let range = if whole {
                entry.range().clone()
            } else {
                from + part.start..from + part.end
            };
            if let Some((key, name)) = Expression::flaw(written) {
                self.say(&range, key, name);
            }
        }
    }

    pub(super) fn found(&self) -> bool {
        !self.flaws.is_empty()
    }

    pub(super) fn file(&self) -> &YamlFile {
        self.file
    }

    pub(super) fn path(names: &[&str]) -> Path {
        names.iter().map(|name| Step::key(name)).collect()
    }
}
