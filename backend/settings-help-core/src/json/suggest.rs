//! What fits where the cursor stands in a JSON file.

use alloc::{collections::BTreeSet, format, string::String, vec, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Offer, Sort};

use super::{
    outline::Outline,
    reader::{Reader, Role},
    token::{Sign, Token},
};

#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(super) struct Suggest<'a> {
    text: &'a str,
    outline: &'a Outline,
}

impl Suggest<'_> {
    pub(super) fn at(self, byte: usize) -> Option<(Range<usize>, Vec<Offer>)> {
        let tokens = Token::all(self.text);
        let mut reader = Reader::default();
        let mut last = None;
        let mut under = None;
        for token in &tokens {
            let range = token.range();
            if token.is_plain() && range.start < byte && byte <= range.end {
                under = Some(token);
                break;
            }
            if range.end > byte {
                break;
            }
            reader.take(token, self.text);
            last = Some(token);
        }
        let closed = under.is_some_and(|token| token.sign() == Sign::Text);
        if closed && under.is_some_and(|token| token.range().end == byte) {
            return None;
        }
        // Two values never stand side by side.
        if under.is_none() && last.is_some_and(|last| !Self::opens(last)) {
            return None;
        }
        let quoted = under.filter(|token| token.sign() != Sign::Word);
        let offers = match reader.role() {
            Role::Name => self.names(&reader, under, quoted.is_some()),
            Role::Value => self.values(&reader, under, quoted.is_some()),
        };
        let range = match (quoted, under) {
            (Some(token), _) => token.inside(),
            (None, Some(token)) => token.range().clone(),
            (None, None) => byte..byte,
        };
        Some((range, offers))
    }

    fn opens(token: &Token) -> bool {
        matches!(
            token.sign(),
            Sign::Open | Sign::ListOpen | Sign::Colon | Sign::Comma
        )
    }

    /// The names other objects in the same place have and this one lacks.
    fn names(self, reader: &Reader, under: Option<&Token>, quoted: bool) -> Vec<Offer> {
        let Some(level) = reader.level() else {
            return Vec::new();
        };
        let fields = || self.outline.fields().iter();
        let written = under.map(Token::range);
        let here = fields().filter(|field| field.object() == level.number());
        let here = here.filter(|field| written != Some(field.name_range()));
        let mut met: BTreeSet<&str> = here.map(|field| field.name().as_str()).collect();
        let alike = fields().filter(|field| field.path() == level.path());
        let alike = alike.filter(|field| field.object() != level.number());
        alike
            .filter(|field| met.insert(field.name()))
            .map(|field| Self::name(field.name(), quoted))
            .collect()
    }

    fn name(name: &str, quoted: bool) -> Offer {
        if quoted {
            return Offer::plain(name, Sort::Property);
        }
        Self::written(
            format!("\"{name}\""),
            &format!("\"{name}\": "),
            Sort::Property,
        )
    }

    /// The values the same field has elsewhere, then JSON's own words.
    fn values(self, reader: &Reader, under: Option<&Token>, quoted: bool) -> Vec<Offer> {
        let path = reader.value_path();
        let written = under.map(Token::range);
        let known = self.outline.values().iter();
        let known = known.filter(|value| *value.path() == path);
        let known = known.filter(|value| written != Some(value.range()));
        let mut met = BTreeSet::new();
        let mut offers = Vec::new();
        for value in known.filter(|value| met.insert(value.raw().as_str())) {
            let text = value.raw().strip_prefix('"');
            let text = text.and_then(|raw| raw.strip_suffix('"'));
            match (quoted, text) {
                (true, Some(text)) => offers.push(Offer::plain(text, Sort::Value)),
                (true, None) => {}
                (false, _) => {
                    offers.push(Self::written(value.raw().clone(), value.raw(), Sort::Value));
                }
            }
        }
        if !quoted {
            let own = vec!["true", "false", "null"].into_iter();
            let own = own.filter(|word| !met.contains(word));
            offers.extend(own.map(|word| Offer::plain(word, Sort::Keyword)));
        }
        offers
    }

    /// A suggestion written as it stands: `$` and `}` are signs of a snippet.
    fn written(name: String, writes: &str, sort: Sort) -> Offer {
        let plain = !writes.contains(['$', '{', '}', '\\']);
        let snippet = if plain { writes.into() } else { name.clone() };
        let build = Offer::build().name(name.clone()).sort(sort).shape(name);
        build.snippet(snippet).about(None).done()
    }
}
