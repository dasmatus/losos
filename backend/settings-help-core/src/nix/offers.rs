//! What fits where the cursor stands: the options a box has, and the values
//! the one being set takes.

use alloc::{collections::BTreeSet, format, string::String, vec, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Offer, Sort};
use losos_state_core::options::{Alias, Editor, Literal, OptionDoc, OptionsDoc};

use super::{
    statement::{File, Statement},
    token::{Lexer, Sign, Token},
    words::{About, Told},
};

#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(super) struct Suggest<'a> {
    options: &'a OptionsDoc,
    text: &'a str,
    file: &'a File,
}

impl Suggest<'_> {
    /// The letters to replace and what may take their place.
    pub(super) fn at(self, byte: usize) -> Option<(Range<usize>, Vec<Offer>)> {
        if Lexer::in_comment(self.text, byte) {
            return None;
        }
        let statements = self.file.statements();
        let near = statements
            .iter()
            .rfind(|statement| statement.key().start <= byte);
        let Some(near) = near else {
            return Some((byte..byte, self.names(None)));
        };
        if byte <= near.key().end {
            return Some((near.key().clone(), self.names(Some(near))));
        }
        if near.equals().is_some_and(|equals| equals <= byte) && self.reaches(near, byte) {
            return self.values(near, byte);
        }
        let open = near.ended() || near.equals().is_none();
        open.then(|| (byte..byte, self.names(None)))
    }

    /// Whether a place still belongs to the value of a setting.
    fn reaches(self, statement: &Statement, byte: usize) -> bool {
        let end = statement.whole().end;
        let between = self.text.get(end..byte).unwrap_or_default();
        !between.contains([';', '\n'])
    }

    /// The options a person may set that the file does not set already.
    /// `written` is the one whose name is being changed.
    fn names(self, written: Option<&Statement>) -> Vec<Offer> {
        let set = written.is_some_and(|statement| statement.equals().is_some());
        let others = self.file.statements().iter();
        let others = others.filter(|other| written.is_none_or(|one| one.key() != other.key()));
        let taken: BTreeSet<&str> = others.filter_map(|other| other.name(self.text)).collect();
        let shown = self.options.options().iter().filter(|option| {
            let opaque = matches!(option.editor(), Editor::Opaque { .. });
            let closed = option.hidden() || opaque || option.fixed().is_some();
            !closed && !taken.contains(option.name().as_str())
        });
        shown.map(|option| Self::name(option, set)).collect()
    }

    fn name(option: &OptionDoc, set: bool) -> Offer {
        let name = format!("losos.{}", option.name());
        let told = Told::new(option);
        let snippet = if set {
            name.clone()
        } else {
            format!("{name} = {};", Self::blank(option))
        };
        Offer::build()
            .name(name)
            .sort(Sort::Given)
            .shape(told.shape())
            .snippet(snippet)
            .about(told.about())
            .done()
    }

    /// The default to write over; a text with choices opens their list.
    fn blank(option: &OptionDoc) -> String {
        let choices = matches!(option.editor(), Editor::Enum { .. });
        if choices {
            return "\"${1}\"".into();
        }
        let default = option.editor().to_literal(option.default());
        let plain = |literal: &String| !literal.contains(['$', '{', '}', '\\']);
        match default.filter(plain).as_deref() {
            Some("\"\"") => "\"${1}\"".into(),
            Some(literal) if literal.starts_with('"') => {
                format!("\"${{1:{}}}\"", literal.trim_matches('"'))
            }
            Some(literal) => format!("${{1:{literal}}}"),
            None => "${1}".into(),
        }
    }

    fn values(self, near: &Statement, byte: usize) -> Option<(Range<usize>, Vec<Offer>)> {
        let option = self.options.find(Alias::canonical(near.name(self.text)?))?;
        let under = near.value().iter().find(|token| {
            let range = token.range();
            range.start <= byte && byte <= range.end
        });
        let raws = Self::literals(option);
        match under {
            Some(token) if Self::inside(token, byte) => {
                let texts = raws.into_iter().filter_map(|(raw, about)| {
                    let text = Literal::new(&raw).string()?;
                    (!text.is_empty()).then(|| Self::value(&text, about))
                });
                let closed = token.sign() == Sign::Text;
                let end = token.range().end - usize::from(closed);
                Some((token.range().start + 1..end, texts.collect()))
            }
            Some(token) if token.sign() == Sign::Word => {
                Some((token.range().clone(), Self::offered(raws)))
            }
            None if near.value().is_empty() => Some((byte..byte, Self::offered(raws))),
            _ => None,
        }
    }

    /// Whether a place is between the quotes of a text.
    fn inside(token: &Token, byte: usize) -> bool {
        match token.sign() {
            Sign::OpenText => token.range().start < byte,
            Sign::Text => token.range().start < byte && byte < token.range().end,
            _ => false,
        }
    }

    fn offered(raws: Vec<(String, Option<About>)>) -> Vec<Offer> {
        let offers = raws.into_iter();
        offers
            .map(|(raw, about)| Self::value(&raw, about))
            .collect()
    }

    fn value(raw: &str, about: Option<About>) -> Offer {
        Offer::build()
            .name(raw.into())
            .sort(Sort::Value)
            .shape(raw.into())
            .snippet(raw.into())
            .about(about.map(|about| about.key().into()))
            .done()
    }

    /// Every value worth naming, as Nix writes it, the default first.
    fn literals(option: &OptionDoc) -> Vec<(String, Option<About>)> {
        let default = option.editor().to_literal(option.default());
        let current = option.editor().to_literal(option.current());
        let mut found: Vec<(String, Option<About>)> = Vec::new();
        let told = [(default, About::Default), (current, About::Current)];
        let told = told
            .into_iter()
            .filter_map(|(raw, about)| Some((raw?, Some(about))));
        let choices = Self::choices(option.editor()).into_iter();
        for (raw, about) in told.chain(choices.map(|raw| (raw, None))) {
            if !found.iter().any(|(known, _)| *known == raw) {
                found.push((raw, about));
            }
        }
        found
    }

    fn choices(editor: &Editor) -> Vec<String> {
        match editor {
            Editor::Bool => vec!["true".into(), "false".into()],
            Editor::Enum { values } => values.iter().map(|value| Literal::quote(value)).collect(),
            Editor::Nullable { inner } => {
                let mut choices = vec!["null".into()];
                choices.extend(Self::choices(inner));
                choices
            }
            _ => Vec::new(),
        }
    }
}
