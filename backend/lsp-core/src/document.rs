//! One open text and what the editor asks of it.

use alloc::{boxed::Box, format, string::String, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Call, Language, Offer, Offers, Sort};
use serde_json::{json, Value};

use crate::host::Host;
use crate::wishes::Wishes;

#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Document {
    text: Box<dyn Language>,
}

impl Document {
    /// The offset of a place the editor names by line and character.
    pub(crate) fn offset(&self, position: &Value) -> Option<usize> {
        let part = |name| usize::try_from(position.get(name)?.as_u64()?).ok();
        Some(self.text.place().offset(part("line")?, part("character")?))
    }

    fn range(&self, range: &Range<usize>) -> Value {
        let place = |at| {
            let (line, character) = self.text.place().line(at);
            json!({ "line": line, "character": character })
        };
        json!({ "start": place(range.start), "end": place(range.end) })
    }

    pub(crate) fn diagnostics(&self, host: &impl Host) -> Value {
        let flaws = self.text.flaws().into_iter();
        flaws
            .map(|flaw| {
                let says = if flaw.translated() {
                    host.says(flaw.says(), flaw.holes())
                } else {
                    flaw.says().clone()
                };
                json!({
                    "range": self.range(flaw.range()),
                    "severity": flaw.severity().number(),
                    "source": "losos",
                    "message": says,
                })
            })
            .collect()
    }

    fn about(host: &impl Host, key: Option<&String>) -> Option<String> {
        key.map(|key| host.says(key, &[]))
    }

    /// Whether a list is wanted that the editor asked for by itself, after
    /// `trigger`: a space also stands between any two words, a dash between
    /// two numbers, and a bracket or a `#` in most code.
    fn wanted(&self, at: usize, offers: &Offers, trigger: Option<&str>) -> bool {
        if let Some(opens) = trigger.and_then(|typed| self.text.opens(at, typed)) {
            return opens;
        }
        let only = |sort| offers.offers().iter().all(|offer| offer.sort() == sort);
        let linked = [Sort::Page, Sort::Heading, Sort::Tag, Sort::File];
        match trigger {
            Some(" ") => only(Sort::Property),
            Some("-") => only(Sort::Colour),
            Some("[" | "#") => {
                let mut sorts = offers.offers().iter().map(Offer::sort);
                sorts.all(|sort| linked.contains(&sort))
            }
            _ => true,
        }
    }

    pub(crate) fn completion(
        &self,
        at: usize,
        trigger: Option<&str>,
        wishes: Wishes,
        host: &impl Host,
    ) -> Value {
        let found = self.text.offers(at);
        let Some(found) = found.filter(|found| self.wanted(at, found, trigger)) else {
            return json!([]);
        };
        let range = self.range(found.range());
        let offers = found.offers().iter().enumerate();
        offers
            .map(|(order, offer)| {
                let snippet = wishes.snippets() && offer.snippet() != offer.name();
                let text = if snippet {
                    // A snippet's own escape sign, which starts a TeX command.
                    offer.snippet().replace('\\', "\\\\")
                } else {
                    offer.name().clone()
                };
                json!({
                    "label": offer.name(),
                    "kind": offer.sort().number(),
                    "detail": offer.shape(),
                    "documentation": Document::about(host, offer.about().as_ref()),
                    // The language's own order, not the alphabet's.
                    "sortText": format!("{order:03}"),
                    "insertTextFormat": if snippet { 2 } else { 1 },
                    "textEdit": { "range": range, "newText": text },
                })
            })
            .collect()
    }

    pub(crate) fn hover(&self, at: usize, host: &impl Host) -> Value {
        let Some(found) = self.text.hover(at) else {
            return Value::Null;
        };
        let text = format!(
            "```{}\n{}\n```\n\n{}",
            self.text.fence(),
            found.shape(),
            Document::about(host, found.about().as_ref()).unwrap_or_default()
        );
        json!({
            "contents": { "kind": "markdown", "value": text.trim_end() },
            "range": self.range(found.range()),
        })
    }

    pub(crate) fn signature(&self, at: usize, host: &impl Host) -> Value {
        let Some(call) = self.text.call(at) else {
            return Value::Null;
        };
        let takes = call.takes().join(", ");
        json!({
            "signatures": [{
                "label": format!("{}({takes}) -> {}", call.name(), call.gives()),
                "documentation": Document::about(host, call.about().as_ref()),
                "parameters": Document::parameters(&call),
            }],
            "activeSignature": 0,
            "activeParameter": call.argument(),
        })
    }

    /// Where each argument stands in the shape, in UTF-16 units.
    fn parameters(call: &Call) -> Vec<Value> {
        let mut from = call.name().encode_utf16().count() + 1;
        let takes = call.takes().iter();
        takes
            .map(|takes| {
                let to = from + takes.encode_utf16().count();
                let label = json!({ "label": [from, to] });
                from = to + 2;
                label
            })
            .collect()
    }

    /// The text's parts, for the editor's outline.
    pub(crate) fn symbols(&self, uri: &str) -> Value {
        let parts = self.text.parts().into_iter();
        parts
            // An editor refuses an outline with a nameless line in it.
            .filter(|part| !part.says().trim().is_empty())
            .map(|part| {
                json!({
                    "name": part.says(),
                    "kind": 12,
                    "location": { "uri": uri, "range": self.range(part.range()) },
                })
            })
            .collect()
    }
}
