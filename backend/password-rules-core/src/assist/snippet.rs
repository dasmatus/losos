//! What choosing a word writes into the script.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::dictionary::Word;

impl Word {
    /// What choosing it writes, with `${1:…}` where something is filled in.
    #[must_use]
    pub fn snippet(self) -> String {
        if self.is_call() {
            let takes: Vec<String> = (1..).zip(self.takes()).map(Self::hole).collect();
            return format!("{}({})", self.name(), takes.join(", "));
        }
        match self.name() {
            "rule" => "rule \"${1:sentence}\" {\n    ${2}\n}",
            "let" => "let ${1:name} = ${2:value};",
            "const" => "const ${1:name} = ${2:value};",
            "if" => "if ${1:condition} {\n    ${2}\n}",
            "else" => "else {\n    ${1}\n}",
            "for" => "for ${1:one} in ${2:list} {\n    ${3}\n}",
            "while" => "while ${1:condition} {\n    ${2}\n}",
            "loop" => "loop {\n    ${1}\n}",
            "switch" => "switch ${1:value} {\n    ${2:1} => ${3:true},\n    _ => ${4:false},\n}",
            "break" => "break;",
            "continue" => "continue;",
            other => other,
        }
        .to_string()
    }

    fn hole((at, takes): (usize, &&'static str)) -> String {
        let (name, kind) = takes.split_once(": ").unwrap_or((takes, ""));
        if kind.starts_with("string") {
            format!("\"${{{at}:{name}}}\"")
        } else {
            format!("${{{at}:{name}}}")
        }
    }
}
