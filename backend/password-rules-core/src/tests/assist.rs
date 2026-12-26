use alloc::{format, string::String, vec::Vec};

use super::Ask;
use crate::{Assist, Kind, Program, Word};
use losos_editor_core::Sort;

mod explain;
mod offers;

/// A script with `|` where the cursor stands.
struct Written {
    script: String,
    at: usize,
}

impl Written {
    fn new(text: &str) -> Written {
        let at = text.find('|').unwrap_or(text.len());
        Written {
            script: text.replacen('|', "", 1),
            at: text[..at].encode_utf16().count(),
        }
    }

    /// The names offered at the cursor, or nothing.
    fn names(&self) -> Option<Vec<String>> {
        let offers = Assist::new(&self.script).offers(self.at)?;
        let names = offers.offers().iter().map(|offer| offer.name().clone());
        Some(names.collect())
    }

    fn offers(&self, name: &str) -> bool {
        self.names()
            .is_some_and(|names| names.iter().any(|offer| offer == name))
    }
}

/// A value of a kind, as a script writes it.
fn sample(kind: &str) -> &'static str {
    match kind.split(" | ").next() {
        Some("string") => "\"a\"",
        Some("int") => "1",
        _ => "[1, 2]",
    }
}

#[test]
fn every_call_the_editor_offers_is_one_the_language_has() {
    for word in Word::all().filter(|word| word.is_call()) {
        let takes: Vec<&str> = word
            .takes()
            .iter()
            .filter_map(|takes| takes.split_once(": "))
            .map(|(_, kind)| match (word.name(), kind) {
                ("contains" | "index_of", _) => "PART",
                _ => sample(kind),
            })
            .collect();
        let call = format!("{}({})", word.name(), takes.join(", "));
        let on = [
            (Kind::Text, "\"12a\"", "\"a\""),
            (Kind::Number, "7", "1"),
            (Kind::Truth, "true", "1"),
            (Kind::List, "[1, 2, 3]", "1"),
            (Kind::Map, "#{a: 1}", "\"a\""),
        ];
        let bodies: Vec<String> = if word.sort() == Sort::Function {
            [call].into()
        } else {
            on.iter()
                .filter(|(kind, ..)| word.fits(*kind))
                .map(|(_, value, part)| {
                    let value = value.replace(
                        "12a",
                        if word.name() == "parse_int" {
                            "12"
                        } else {
                            "12a"
                        },
                    );
                    format!("let it = {value}; it.{}", call.replace("PART", part))
                })
                .collect()
        };
        for body in bodies {
            let gives = match word.gives() {
                Kind::Nothing | Kind::Any => String::from("true"),
                Kind::Number => String::from("type_of(it) == \"i64\""),
                kind => format!("type_of(it) == \"{}\"", kind.name()),
            };
            let script = format!("rule \"it\" {{ let it = {{ {body} }}; {gives} }}");
            assert_eq!(Ask::judged(&script, "x"), Ok([true].into()), "{script}");
        }
    }
}

#[test]
fn every_snippet_is_a_script_once_it_is_filled_in() {
    for word in Word::all().filter(|word| word.sort() == Sort::Keyword) {
        let mut filled = word.snippet();
        for (hole, text) in [
            ("${1:sentence}", "It"),
            ("${1:name}", "one"),
            ("${2:value}", "1"),
            ("${1:condition}", "true"),
            ("${1:one}", "one"),
            ("${2:list}", "[1]"),
            ("${1:value}", "1"),
            ("${2:1}", "1"),
            ("${3:true}", "true"),
            ("${4:false}", "false"),
            ("${1}", "1;"),
            ("${2}", "1;"),
            ("${3}", "1;"),
        ] {
            filled = filled.replace(hole, text);
        }
        assert!(!filled.contains("${"), "a hole nobody filled: {filled}");
        let script = match word.name() {
            "else" => format!("if true {{ 1; }} {filled}"),
            "in" => String::from("1 in [1]"),
            "break" | "continue" => format!("loop {{ {filled} }}"),
            _ => filled,
        };
        assert!(Program::read(&script).is_ok(), "{script}");
    }
}
