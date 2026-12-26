//! Help in a script, and in the tags of a mini-app.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Call, Hover};

use crate::answer::Within;
use crate::api::{Api, Frame, Member};
use crate::kind::Kind;
use crate::reader::{Dialect, Reader};
use crate::token::{Shape, Zone};
use crate::value::Script;

mod expression;
mod flaws;
mod offers;
mod spot;
mod write;

#[derive(Debug)]
pub(crate) struct ScriptHelp<'a> {
    script: Script<'a>,
    within: Within<'a>,
    files: &'a [String],
}

impl<'a> ScriptHelp<'a> {
    pub(crate) fn new(
        text: &'a str,
        frame: Frame,
        within: Within<'a>,
        files: &'a [String],
    ) -> ScriptHelp<'a> {
        let dialect = match frame {
            Frame::Widget | Frame::Expression => Dialect::Script,
            Frame::App => Dialect::Jsx,
        };
        ScriptHelp {
            script: Script::new(Reader::new(text, dialect), Api::new(frame)),
            within,
            files,
        }
    }

    /// The key of a chosen text's description: only readings have one.
    fn choice_about(kind: &Kind, text: &str) -> Option<String> {
        let reading = matches!(kind, Kind::Named(name) if name == "Reading");
        reading.then(|| format!("codeHelp.reading.{text}"))
    }

    pub(crate) fn hover(&self, at: usize) -> Option<Hover> {
        self.script.begin();
        let reader = self.script.reader();
        if reader.quiet(at) {
            return None;
        }
        // Between two pieces the one after the place counts.
        let next = reader.before(at + 1).checked_sub(1);
        let index = next
            .filter(|index| reader.token(*index).is_some_and(|token| at <= token.to()))
            .or_else(|| reader.touching(at))?;
        let token = reader.token(index)?;
        let (shape, about) = match token.shape() {
            Shape::Text { .. } => {
                let about = Self::choice_about(&self.script.text_wants(index), token.inside());
                (token.text().to_string(), Some(about?))
            }
            Shape::Word if token.zone() == Zone::Tag => self.tag_word(index)?,
            Shape::Word => self.word(index)?,
            _ => return None,
        };
        let range = self.within.range(&(token.from()..token.to()));
        Some(Hover::new(range, shape, about))
    }

    fn told(member: &Member) -> (String, Option<String>) {
        (member.shape(), member.about().clone())
    }

    /// A component or one of its props.
    fn tag_word(&self, index: usize) -> Option<(String, Option<String>)> {
        let script = &self.script;
        let text = script.reader().token(index)?.text();
        let before = index.checked_sub(1)?;
        if script.is_at('<', before) || script.is_at('/', before) {
            let props = script.api().props(text)?;
            let names: Vec<&str> = props.iter().map(|prop| prop.name().as_str()).collect();
            let shape = format!("<{}>", [&[text][..], &names].concat().join(" "));
            return Some((shape, Some(format!("codeHelp.{text}"))));
        }
        let props = script.api().props(&script.tag_name(index)?)?;
        let prop = props.iter().find(|prop| prop.name() == text)?;
        Some(Self::told(prop))
    }

    fn word(&self, index: usize) -> Option<(String, Option<String>)> {
        let script = &self.script;
        let text = script.reader().token(index)?.text();
        if index > 0 && script.is_at('.', index - 1) {
            let kind = script.before(index - 1);
            if let Some(member) = script.api().member(&kind, text) {
                return Some(Self::told(&member));
            }
            let kind = script.member(&kind, text);
            return (kind != Kind::Any).then(|| (format!("{text}: {}", kind.says()), None));
        }
        if let Some(member) = self.key_member(index) {
            return Some(Self::told(&member));
        }
        if let Some(own) = script.names().find(text, index) {
            let kind = script.own(own, 0);
            return Some((format!("{text}: {}", kind.says()), None));
        }
        let globals = script.api().globals();
        let global = globals.iter().find(|global| global.name() == text)?;
        Some(Self::told(global))
    }

    /// The option a field of an object sets.
    fn key_member(&self, index: usize) -> Option<Member> {
        let open = self.script.reader().around(index)?;
        let name = self.script.key(open, index)?;
        let options = self.script.wanted(open);
        self.script.api().member(&options, &name)
    }

    pub(crate) fn call(&self, at: usize) -> Option<Call> {
        self.script.begin();
        let reader = self.script.reader();
        let index = reader.before(at);
        if reader.quiet(at) || reader.zone_at(at) == Zone::Tag {
            return None;
        }
        let mut open = reader.around_new(index)?;
        loop {
            if let Some((signature, name)) = self.script.called(open) {
                let token = reader.token(name)?;
                let takes: Vec<String> = signature
                    .takes()
                    .iter()
                    .map(|takes| takes.says().clone())
                    .collect();
                let argument = reader.part(open, index);
                if argument >= takes.len() {
                    return None;
                }
                let call = Call::build()
                    .at(self.within.range(&(token.from()..token.to())).start)
                    .name(token.text().to_string())
                    .takes(takes)
                    .gives(signature.says().clone())
                    .argument(argument)
                    .about(self.word(name).and_then(|(_, about)| about));
                return Some(call.done());
            }
            // The body of a function is not an argument being written.
            let body = open.checked_sub(1).and_then(|before| reader.token(before));
            let body = body.is_some_and(|token| token.shape() == Shape::Arrow || token.is(')'));
            if body && self.script.is_at('{', open) {
                return None;
            }
            open = reader.around(open)?;
        }
    }
}
