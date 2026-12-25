//! One open script and what the editor asks of it.

use alloc::{format, string::String, vec::Vec};
use core::ops::Range;

use losos_password_rules_core::{Assist, Offer, Program, Setting, Sort, Word};
use serde_json::{json, Value};

use crate::meanings::Meanings;
use crate::wishes::Wishes;

#[derive(Debug, losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Document {
    script: String,
}

impl Document {
    /// The offset of a place the editor names by line and character.
    pub(crate) fn offset(&self, position: &Value) -> Option<usize> {
        let part = |name| usize::try_from(position.get(name)?.as_u64()?).ok();
        let assist = Assist::new(&self.script);
        Some(assist.place().offset(part("line")?, part("character")?))
    }

    fn range(assist: &Assist<'_>, range: &Range<usize>) -> Value {
        let place = |at| {
            let (line, character) = assist.place().line(at);
            json!({ "line": line, "character": character })
        };
        json!({ "start": place(range.start), "end": place(range.end) })
    }

    /// The one mistake a script is refused for, or nothing. Some mistakes
    /// show only when a rule runs, so the rules judge a made-up password.
    pub(crate) fn diagnostics(&self, now: u64) -> Value {
        if self.script.trim().is_empty() {
            return json!([]);
        }
        let setting = Setting::new("jan", now);
        let judged = Program::read(&self.script)
            .and_then(|program| program.judge("Correct-Horse-Battery-9", setting));
        let (line, column, says) = match &judged {
            Ok(outcomes) if !outcomes.is_empty() => return json!([]),
            Ok(_) => (None, None, "write at least one rule \"...\" { ... }"),
            Err(flaw) => (flaw.line(), flaw.column(), flaw.says()),
        };
        let assist = Assist::new(&self.script);
        let at = assist.mark(line.unwrap_or(1), column.unwrap_or(1));
        json!([{
            "range": Document::range(&assist, &at),
            "severity": 1,
            "source": "losos",
            "message": says,
        }])
    }

    pub(crate) fn completion(&self, at: usize, wishes: Wishes, meanings: &impl Meanings) -> Value {
        let assist = Assist::new(&self.script);
        let Some(found) = assist.offers(at) else {
            return json!([]);
        };
        let range = Document::range(&assist, found.range());
        let offers = found.offers().iter().enumerate();
        offers
            .map(|(order, offer)| {
                let snippet = wishes.snippets() && offer.snippet() != offer.name();
                let text = if snippet {
                    offer.snippet()
                } else {
                    offer.name()
                };
                json!({
                    "label": offer.name(),
                    "kind": Document::kind(offer),
                    "detail": offer.shape(),
                    "documentation": offer.word().map(|word| meanings.meaning(word)),
                    // The language's own order, not the alphabet's.
                    "sortText": format!("{order:03}"),
                    "insertTextFormat": if snippet { 2 } else { 1 },
                    "textEdit": { "range": range, "newText": text },
                })
            })
            .collect()
    }

    /// The protocol's number for the icon of a suggestion.
    fn kind(offer: &Offer) -> u8 {
        match offer.sort() {
            Sort::Method => 2,
            Sort::Function => 3,
            Sort::Own => 6,
            Sort::Value => 12,
            Sort::Keyword => 14,
            Sort::Given => 21,
        }
    }

    pub(crate) fn hover(&self, at: usize, meanings: &impl Meanings) -> Value {
        let assist = Assist::new(&self.script);
        let Some(found) = assist.hover(at) else {
            return Value::Null;
        };
        let meaning = found.word().map(|word| meanings.meaning(word));
        let text = format!(
            "```rhai\n{}\n```\n\n{}",
            found.shape(),
            meaning.unwrap_or_default()
        );
        json!({
            "contents": { "kind": "markdown", "value": text.trim_end() },
            "range": Document::range(&assist, found.range()),
        })
    }

    pub(crate) fn signature(&self, at: usize, meanings: &impl Meanings) -> Value {
        let Some(call) = Assist::new(&self.script).call(at) else {
            return Value::Null;
        };
        let word = call.word();
        json!({
            "signatures": [{
                "label": word.shape(),
                "documentation": meanings.meaning(word),
                "parameters": Document::parameters(word),
            }],
            "activeSignature": 0,
            "activeParameter": call.argument(),
        })
    }

    /// Where each argument stands in the shape, which is all ASCII.
    fn parameters(word: Word) -> Vec<Value> {
        let mut from = word.name().len() + 1;
        let takes = word.takes().iter();
        takes
            .map(|takes| {
                let to = from + takes.len();
                let label = json!({ "label": [from, to] });
                from = to + 2;
                label
            })
            .collect()
    }

    /// The rules, for the editor's outline.
    pub(crate) fn symbols(&self, uri: &str) -> Value {
        let assist = Assist::new(&self.script);
        let sentences = assist.sentences().into_iter();
        sentences
            // An editor refuses an outline with a nameless line in it.
            .filter(|sentence| !sentence.says().trim().is_empty())
            .map(|sentence| {
                let range = Document::range(&assist, sentence.range());
                json!({
                    "name": sentence.says(),
                    "kind": 12,
                    "location": { "uri": uri, "range": range },
                })
            })
            .collect()
    }
}
