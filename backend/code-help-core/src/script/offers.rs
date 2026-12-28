//! The suggestions at a place of a script.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Offer, Offers, Sort};

use super::spot::Spot;
use super::ScriptHelp;
use crate::answer::Within;
use crate::api::Frame;
use crate::kind::Kind;
use crate::names::Source;
use crate::token::{Shape, Zone};

impl ScriptHelp<'_> {
    pub(crate) fn offers(&self, at: usize) -> Option<Offers> {
        self.script.begin();
        let reader = self.script.reader();
        if reader.quiet(at) {
            return None;
        }
        let typed = reader
            .touching(at)
            .and_then(|index| Some((index, reader.token(index)?)));
        let (index, from) = match typed {
            Some((index, token)) => match token.shape() {
                Shape::Text { closed } if at < token.to() || !closed => {
                    return self.in_text(index, at);
                }
                Shape::Number => return None,
                Shape::Word => (index, token.from()),
                _ => (index + 1, at),
            },
            None => (reader.before(at), at),
        };
        let spot = self.spot(index, from)?;
        self.within.offers(from, at, self.fitting(&spot, index, at))
    }

    /// The texts that fit between the quotes of the piece at `index`.
    fn in_text(&self, index: usize, at: usize) -> Option<Offers> {
        let token = self.script.reader().token(index)?;
        // The rest of a text in backquotes has no quote of its own.
        if token.text().starts_with('}') {
            return None;
        }
        let kind = self.script.text_wants(index);
        let offers = if kind == Kind::Named("File".to_string()) {
            Within::texts(self.files, Sort::File, |_| None)
        } else {
            let choices = self.script.api().choices(&kind)?;
            let about = |text: &str| Self::choice_about(&kind, text);
            Within::texts(&choices, Sort::Value, about)
        };
        self.within.offers(token.from() + 1, at, offers)
    }

    fn fitting(&self, spot: &Spot, index: usize, at: usize) -> Vec<Offer> {
        let api = self.script.api();
        let rest = self.script.reader().text().get(at..).unwrap_or_default();
        let rest = rest.trim_start_matches(|letter: char| letter.is_alphanumeric());
        let called = rest.starts_with('(');
        match spot {
            Spot::Member(kind) => {
                let members = api.members(kind);
                let mut offers: Vec<Offer> = members
                    .iter()
                    .map(|member| Self::member(member, called, false))
                    .collect();
                if *kind == Kind::Named("Entry".to_string()) {
                    offers.extend(self.script.entry_fields().iter().map(Self::own_field));
                }
                offers
            }
            Spot::Field { of, written } => {
                let members = api.members(of);
                let offers = members.iter().map(|member| match written {
                    true => Self::option(member, rest.starts_with(':')),
                    false => Self::member(member, true, false),
                });
                offers.collect()
            }
            Spot::Component => {
                let names = api
                    .components()
                    .into_iter()
                    .filter(|name| name != "Fragment");
                names.map(|name| Self::component(&name, false)).collect()
            }
            Spot::Prop { of } => self.props(of, index, rest.starts_with('=')),
            Spot::Value | Spot::Statement => self.names(*spot == Spot::Statement, index, called),
        }
    }

    /// The props a tag does not have yet.
    fn props(&self, of: &str, index: usize, valued: bool) -> Vec<Offer> {
        let mut props = self.script.api().props(of).unwrap_or_default();
        let written = self.script.written_props(index);
        props.retain(|prop| !written.iter().any(|name| name == prop.name()));
        let offers = props.iter().map(|prop| self.prop(prop, valued));
        offers.collect()
    }

    /// The names that can be used, the script's own first.
    fn names(&self, statement: bool, index: usize, called: bool) -> Vec<Offer> {
        let mut offers: Vec<Offer> = Vec::new();
        for own in self.script.names().at(index) {
            if offers.iter().any(|offer| offer.name() == own.name()) {
                continue;
            }
            let function = *own.source() == Source::Function;
            let kind = self.script.own(own, 0);
            let kind = if function {
                "function".to_string()
            } else {
                kind.says()
            };
            let offer = Offer::build()
                .name(own.name().to_string())
                .sort(if function { Sort::Function } else { Sort::Own })
                .shape(format!("{}: {kind}", own.name()))
                .snippet(own.name().to_string())
                .about(None);
            offers.push(offer.done());
        }
        let globals = self.script.api().globals();
        let globals = globals
            .iter()
            .map(|global| Self::member(global, called, true));
        offers.extend(globals);
        offers.extend(match self.script.api().frame() {
            Frame::Expression => Self::literals(),
            _ => Self::keywords(statement),
        });
        let components = self.script.api().components().into_iter();
        let components = components.filter(|name| !statement && name != "Fragment");
        offers.extend(components.map(|name| Self::component(&name, true)));
        offers
    }

    /// A field the app gives its own entries.
    fn own_field((name, kind): &(String, Kind)) -> Offer {
        Offer::build()
            .name(name.clone())
            .sort(Sort::Property)
            .shape(format!("{name}: {}", kind.says()))
            .snippet(name.clone())
            .about(None)
            .done()
    }
}

impl crate::value::Script<'_> {
    /// The names of the props written in the tag around a piece, without the
    /// piece itself.
    pub(crate) fn written_props(&self, index: usize) -> Vec<String> {
        let tokens = self.reader().tokens();
        let open = (0..index).rev().find(|at| {
            let token = tokens.get(*at);
            token.is_some_and(|token| token.is('<') && token.zone() == Zone::Tag)
        });
        let from = open.map_or(index, |open| open + 2);
        let inside = tokens.iter().enumerate().skip(from);
        let inside = inside.take_while(|(_, token)| !(token.zone() == Zone::Tag && token.is('>')));
        let props = inside.filter(|(at, token)| {
            *at != index && token.zone() == Zone::Tag && token.shape() == Shape::Word
        });
        props.map(|(_, token)| token.text().to_string()).collect()
    }
}
