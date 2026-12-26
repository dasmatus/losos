//! What fits at the cursor.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Offer, Sort};

use super::{snippet::Spot, YamlFile};
use crate::{
    entry::{Entry, Role, Step},
    expression::Expression,
    kind::Kind,
    names::Names,
    schema::Member,
    types::Type,
};

/// The file with a letter where the cursor stands, so that what is about to
/// be written there has a place.
pub(super) struct Suggest<'a> {
    file: &'a YamlFile,
    at: usize,
    names: Names,
}

impl<'a> Suggest<'a> {
    pub(super) fn new(file: &'a YamlFile, at: usize) -> Suggest<'a> {
        let (before, after) = file.text.split_at(at);
        Suggest {
            file,
            at,
            names: Names::read(&format!("{before}\u{e000}{after}")),
        }
    }

    /// The suggestions, and the byte they replace the text from.
    pub(super) fn offers(&self) -> Option<(usize, Vec<Offer>)> {
        let before = &self.file.text[..self.at];
        if self.file.kind == Kind::CloudInit && "#cloud-config".starts_with(before) {
            let header = Offer::build()
                .name("#cloud-config".to_string())
                .sort(Sort::Keyword)
                .shape("#cloud-config".to_string())
                .snippet("#cloud-config\n".to_string())
                .about(Some("yamlHelp.cloudInit.header".to_string()));
            return Some((0, Vec::from([header.done()])));
        }
        if self.file.is_other() || self.file.kind == Kind::Plain {
            return None;
        }
        let entry = self.names.holding(self.at)?;
        if let Some(found) = self.expression(entry) {
            return Some(found);
        }
        if entry.role() == Role::Block {
            return None;
        }
        let from = entry.range().start;
        let written = &before[from..];
        if written.contains([' ', ':']) {
            return None;
        }
        let types = self.types(entry.place());
        let keys = match entry.role() {
            Role::Value => Vec::new(),
            _ => self.keys(entry, &types),
        };
        // On a line of its own under a key, a mapping is what is begun.
        let begun = matches!(entry.place().last(), Some(Step::Key(_))) && !keys.is_empty();
        let mut offers = Vec::new();
        if !entry.is_key() && !begun {
            offers.extend(types.iter().flat_map(|one| self.words(one, entry)));
        }
        offers.extend(keys);
        Some((from, offers))
    }

    fn types(&self, place: &[Step]) -> Vec<Type> {
        let schema = &self.file.schema;
        schema.at(place, &|step| self.names.action(step))
    }

    fn expression(&self, entry: &Entry) -> Option<(usize, Vec<Offer>)> {
        let within = self.at.checked_sub(entry.range().start)?;
        if self.file.kind != Kind::Workflow {
            return None;
        }
        let parts = Expression::parts(entry);
        let part = parts
            .iter()
            .find(|part| part.start <= within && within <= part.end)?;
        let before = entry.text().get(part.start..within)?;
        let expression = Expression::new(&self.file.schema, &self.names, entry.path());
        let (length, offers) = expression.offers(before);
        Some((self.at - length, offers))
    }

    /// The keys that are not in the mapping yet.
    fn keys(&self, entry: &Entry, types: &[Type]) -> Vec<Offer> {
        let there = self.names.keys(entry.place());
        let after = self.file.text[self.at..]
            .trim_start_matches(|letter: char| letter.is_alphanumeric() || "_-".contains(letter));
        let spot = match entry.role() {
            Role::Key => Spot::Named,
            _ if after.trim_start_matches(' ').starts_with(':') => Spot::Named,
            Role::Inline => Spot::Inline,
            _ => Spot::Line(self.past(entry)),
        };
        let members = types.iter().filter_map(|one| match one {
            Type::Named(mapping) => self.file.schema.members(mapping),
            _ => None,
        });
        let members = members.flatten().filter(Member::is_offered);
        let missing = members.filter(|member| !there.contains(member.name()));
        let offers = missing.map(|member| {
            let name = member.name().clone();
            Offer::build()
                .snippet(spot.writes(&self.file.schema, &name, member.says()))
                .name(name)
                .sort(Sort::Property)
                .shape(member.shape())
                .about(Some(member.about().clone()))
                .done()
        });
        offers.collect()
    }

    /// How far past its line's indentation an entry stands: after a dash.
    fn past(&self, entry: &Entry) -> usize {
        let before = &self.file.text[..entry.range().start];
        let line = before.rsplit('\n').next().unwrap_or_default();
        let blanks = line.len() - line.trim_start_matches(' ').len();
        entry.column() - blanks.min(entry.column())
    }

    /// The words a value of a type may be.
    fn words(&self, one: &Type, entry: &Entry) -> Vec<Offer> {
        let plain = |name: &str| Offer::plain(name, Sort::Value);
        match one {
            Type::Truth => ["true", "false"].map(plain).to_vec(),
            Type::Literal(word) => Vec::from([plain(word)]),
            Type::Named(name) => {
                let words = self.file.schema.choices(name).unwrap_or_default();
                let words = words.into_iter().map(|word| self.word(name, word));
                words.collect()
            }
            Type::Reference(place) => {
                let own = Names::job(entry.path()).and_then(<[Step]>::last);
                let mut names = self.names.top(place);
                names.retain(|name| own != Some(&Step::key(name)));
                names
                    .iter()
                    .map(|name| Offer::plain(name, Sort::Own))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn word(&self, choices: &str, word: String) -> Offer {
        let about: String = self.file.schema.about(choices, &word);
        Offer::build()
            .name(word.clone())
            .sort(Sort::Value)
            .shape(word.clone())
            .snippet(word)
            .about(Some(about))
            .done()
    }
}
