//! What choosing a suggestion writes.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Offer, Sort};

use super::ScriptHelp;
use crate::api::Member;
use crate::kind::Kind;

impl ScriptHelp<'_> {
    /// A member or a name every script has. `called` when its brackets are
    /// there already.
    pub(super) fn member(member: &Member, called: bool, global: bool) -> Offer {
        let snippet = match member.kind() {
            Kind::Function(signature) if !called => {
                let first = signature.takes().first();
                let inside = match first.map(crate::kind::Takes::kind) {
                    None => String::new(),
                    Some(Kind::Named(name)) if matches!(name.as_str(), "Reading" | "File") => {
                        "\"${1}\"".to_string()
                    }
                    Some(Kind::Function(given)) => {
                        let takes = given.takes().first();
                        let takes = takes.map(|takes| format!("${{1:{}}}", takes.name()));
                        format!("({}) => ${{2}}", takes.unwrap_or_default())
                    }
                    Some(_) => "${1}".to_string(),
                };
                format!("{}({inside})", member.name())
            }
            _ => member.name().clone(),
        };
        let sort = match (member.kind(), global) {
            (Kind::Function(_), true) => Sort::Function,
            (Kind::Function(_), false) => Sort::Method,
            (_, true) => Sort::Given,
            (_, false) => Sort::Property,
        };
        Self::offer(member, sort, snippet)
    }

    fn offer(member: &Member, sort: Sort, snippet: String) -> Offer {
        Offer::build()
            .name(member.name().clone())
            .sort(sort)
            .shape(member.shape())
            .snippet(snippet)
            .about(member.about().clone())
            .done()
    }

    /// A field of an object of options.
    pub(super) fn option(member: &Member, valued: bool) -> Offer {
        let name = member.name();
        let snippet = if valued {
            name.clone()
        } else {
            format!("{name}: ${{1}}")
        };
        Self::offer(member, Sort::Property, snippet)
    }

    pub(super) fn prop(&self, prop: &Member, valued: bool) -> Offer {
        let name = prop.name();
        let texts = self.script.api().choices(prop.kind()).is_some();
        let snippet = match prop.kind() {
            _ if valued => name.clone(),
            Kind::Truth => name.clone(),
            _ if texts || *prop.kind() == Kind::Text => format!("{name}=\"${{1}}\""),
            Kind::Function(given) => {
                let takes = given.takes().first();
                let takes = takes.map(|takes| format!("${{1:{}}}", takes.name()));
                format!("{name}={{({}) => ${{2}}}}", takes.unwrap_or_default())
            }
            _ => format!("{name}={{${{1}}}}"),
        };
        Self::offer(prop, Sort::Property, snippet)
    }

    /// A component as a tag; `opens` when its `<` is not written yet.
    pub(super) fn component(name: &str, opens: bool) -> Offer {
        let tag = match name {
            "Page" | "Card" => format!("{name} title=\"${{1}}\">${{2}}</{name}>"),
            "Button" => format!("{name} onClick={{() => ${{1}}}}>${{2}}</{name}>"),
            "Input" | "TextArea" | "Select" => format!(
                "{name} label=\"${{1}}\" value={{${{2}}}} onChange={{(event) => ${{3}}}} />"
            ),
            "Checkbox" => format!(
                "{name} label=\"${{1}}\" checked={{${{2}}}} onChange={{(event) => ${{3}}}} />"
            ),
            "Progress" => format!("{name} value={{${{1}}}} />"),
            "Stat" => format!("{name} label=\"${{1}}\" value={{${{2}}}} />"),
            "Table" => format!("{name} columns={{[${{1}}]}} rows={{${{2}}}} />"),
            _ => format!("{name}>${{1}}</{name}>"),
        };
        Offer::build()
            .name(name.to_string())
            .sort(Sort::Class)
            .shape(format!("<{name}>"))
            .snippet(if opens { format!("<{tag}") } else { tag })
            .about(Some(format!("codeHelp.{name}")))
            .done()
    }

    pub(super) fn keywords(statement: bool) -> Vec<Offer> {
        let written: &[(&str, &str)] = if statement {
            &[
                ("const", "const ${1:name} = ${2};"),
                ("let", "let ${1:name} = ${2};"),
                ("if", "if (${1}) {\n\t${2}\n}"),
                ("for", "for (const ${1:one} of ${2:list}) {\n\t${3}\n}"),
                ("while", "while (${1}) {\n\t${2}\n}"),
                ("function", "function ${1:name}(${2}) {\n\t${3}\n}"),
                ("return", "return ${1};"),
                ("try", "try {\n\t${1}\n} catch (${2:error}) {\n\t${3}\n}"),
                ("else", "else {\n\t${1}\n}"),
                ("await", "await "),
                ("async", "async "),
                ("switch", "switch (${1}) {\n\tcase ${2}:\n\t\t${3}\n}"),
                ("throw", "throw "),
                ("break", "break;"),
                ("continue", "continue;"),
            ]
        } else {
            &[
                ("await", "await "),
                ("async", "async "),
                ("new", "new "),
                ("true", "true"),
                ("false", "false"),
                ("null", "null"),
                ("undefined", "undefined"),
                ("typeof", "typeof "),
                ("function", "function (${1}) {\n\t${2}\n}"),
            ]
        };
        let offers = written.iter().map(|(name, snippet)| {
            Offer::build()
                .name((*name).to_string())
                .sort(Sort::Keyword)
                .shape((*name).to_string())
                .snippet((*snippet).to_string())
                .about(None)
                .done()
        });
        offers.collect()
    }
}
