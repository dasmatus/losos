//! One YAML file being written.

use alloc::{string::String, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Part, Place};

use crate::{
    entry::{Path, Step},
    kind::Kind,
    names::Names,
    schema::Schema,
    types::Type,
};

mod checks;
mod flaws;
mod hover;
mod offers;
mod snippet;
mod syntax;

use checks::Checks;
use offers::Suggest;
use syntax::Syntax;

pub struct YamlFile {
    kind: Kind,
    text: String,
    schema: Schema,
    names: Names,
}

impl YamlFile {
    #[must_use]
    pub fn new(kind: Kind, text: String) -> YamlFile {
        YamlFile {
            schema: Schema::new(kind),
            names: Names::read(&text),
            kind,
            text,
        }
    }

    /// What may stand at a place.
    fn types(&self, path: &[Step]) -> Vec<Type> {
        self.schema.at(path, &|step| self.names.action(step))
    }

    /// Text that cloud-init reads and that is no YAML: a script, a list of
    /// addresses, a template or several parts.
    fn is_other(&self) -> bool {
        let first = self.text.lines().next().unwrap_or_default();
        let marks = [
            "#!",
            "#include",
            "#cloud-boothook",
            "#part-handler",
            "#upstart-job",
        ];
        let marks = marks
            .into_iter()
            .chain(["## template:", "Content-Type:", "MIME-Version:"]);
        let mut marks = marks.chain(["#cloud-config-archive", "#cloud-config-jsonp"]);
        self.kind == Kind::CloudInit && marks.any(|mark| first.starts_with(mark))
    }

    /// The place whose keys are the file's parts.
    fn parted(&self) -> Path {
        match self.kind {
            Kind::Workflow => Path::from([Step::key("jobs")]),
            Kind::Compose => Path::from([Step::key("services")]),
            Kind::CloudInit | Kind::Plain => Path::new(),
        }
    }
}

impl Language for YamlFile {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "yaml"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        let byte = self.place().byte(at);
        let (from, offers) = Suggest::new(self, byte).offers()?;
        (!offers.is_empty()).then(|| Offers::new(self.place().range(from, byte), offers))
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        self.word(self.place().byte(at))
    }

    fn call(&self, _at: usize) -> Option<Call> {
        None
    }

    fn flaws(&self) -> Vec<Flaw> {
        if self.is_other() || self.text.trim().is_empty() {
            return Vec::new();
        }
        if let Some(broken) = Syntax::new(&self.text).flaw() {
            return Vec::from([broken]);
        }
        if self.kind == Kind::Plain {
            return Vec::new();
        }
        Checks::new(self, Vec::new()).all()
    }

    fn parts(&self) -> Vec<Part> {
        let place = self.parted();
        let entries = self.names.entries().iter();
        let keys = entries.filter(|entry| entry.is_key() && entry.place() == place.as_slice());
        keys.map(|entry| {
            let range = self.place().range(entry.range().start, entry.range().end);
            Part::new(entry.text().clone(), range)
        })
        .collect()
    }

    /// A space opens the list after a key's `:`, a list's `-` and an
    /// expression's braces, and not where it indents a line.
    fn opens(&self, at: usize, typed: &str) -> Option<bool> {
        let before = &self.text[..self.place().byte(at)];
        let marks = [": ", "- ", "{{ "];
        (typed == " ").then(|| marks.iter().any(|mark| before.ends_with(mark)))
    }
}
