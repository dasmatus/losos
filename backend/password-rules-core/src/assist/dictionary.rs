//! Every word of the language an editor can offer. The words this language
//! adds come first, Rhai's own after them.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::kind::{Kind, Sort};

/// A word: its name, what it is for, what it is called on, what it takes as
/// `name: kind` and what it answers.
type Row = (
    &'static str,
    Sort,
    &'static [Kind],
    &'static [&'static str],
    Kind,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word(&'static Row);

impl Word {
    fn rows() -> impl Iterator<Item = &'static Row> {
        Self::keywords()
            .iter()
            .chain(Self::given())
            .chain(Self::own_methods())
            .chain(Self::methods())
            .chain(Self::functions())
    }

    #[rustfmt::skip]
    fn keywords() -> &'static [Row] {
        &[
            ("rule", Sort::Keyword, &[], &[], Kind::Nothing),
            ("let", Sort::Keyword, &[], &[], Kind::Nothing),
            ("const", Sort::Keyword, &[], &[], Kind::Nothing),
            ("if", Sort::Keyword, &[], &[], Kind::Any),
            ("else", Sort::Keyword, &[], &[], Kind::Any),
            ("for", Sort::Keyword, &[], &[], Kind::Nothing),
            ("in", Sort::Keyword, &[], &[], Kind::Truth),
            ("while", Sort::Keyword, &[], &[], Kind::Nothing),
            ("loop", Sort::Keyword, &[], &[], Kind::Nothing),
            ("switch", Sort::Keyword, &[], &[], Kind::Any),
            ("break", Sort::Keyword, &[], &[], Kind::Nothing),
            ("continue", Sort::Keyword, &[], &[], Kind::Nothing),
            ("true", Sort::Value, &[], &[], Kind::Truth),
            ("false", Sort::Value, &[], &[], Kind::Truth),
        ]
    }

    #[rustfmt::skip]
    fn given() -> &'static [Row] {
        &[
            ("password", Sort::Given, &[], &[], Kind::Text),
            ("name", Sort::Given, &[], &[], Kind::Text),
            ("year", Sort::Given, &[], &[], Kind::Number),
            ("now", Sort::Given, &[], &[], Kind::Number),
        ]
    }

    #[rustfmt::skip]
    fn own_methods() -> &'static [Row] {
        &[
            ("has", Sort::Method, &[Kind::Text], &["word: string | int | array"], Kind::Truth),
            ("times", Sort::Method, &[Kind::Text], &["word: string | array"], Kind::Number),
            ("matches", Sort::Method, &[Kind::Text], &["pattern: string"], Kind::Truth),
            ("find_all", Sort::Method, &[Kind::Text], &["pattern: string"], Kind::List),
            ("lowercase", Sort::Method, &[Kind::Text], &[], Kind::Number),
            ("uppercase", Sort::Method, &[Kind::Text], &[], Kind::Number),
            ("digits", Sort::Method, &[Kind::Text], &[], Kind::Number),
            ("symbols", Sort::Method, &[Kind::Text], &[], Kind::Number),
        ]
    }

    #[rustfmt::skip]
    fn methods() -> &'static [Row] {
        &[
            ("len", Sort::Method, &[Kind::Text, Kind::List, Kind::Map], &[], Kind::Number),
            ("is_empty", Sort::Method, &[Kind::Text, Kind::List, Kind::Map], &[], Kind::Truth),
            ("contains", Sort::Method, &[Kind::Text, Kind::List, Kind::Map], &["part: any"], Kind::Truth),
            ("index_of", Sort::Method, &[Kind::Text, Kind::List], &["part: any"], Kind::Number),
            ("starts_with", Sort::Method, &[Kind::Text], &["start: string"], Kind::Truth),
            ("ends_with", Sort::Method, &[Kind::Text], &["end: string"], Kind::Truth),
            ("sub_string", Sort::Method, &[Kind::Text], &["start: int", "length: int"], Kind::Text),
            ("split", Sort::Method, &[Kind::Text], &["separator: string"], Kind::List),
            ("to_upper", Sort::Method, &[Kind::Text], &[], Kind::Text),
            ("to_lower", Sort::Method, &[Kind::Text], &[], Kind::Text),
            ("parse_int", Sort::Method, &[Kind::Text], &[], Kind::Number),
            ("push", Sort::Method, &[Kind::List], &["value: any"], Kind::Nothing),
            ("extract", Sort::Method, &[Kind::List], &["start: int", "length: int"], Kind::List),
            ("reverse", Sort::Method, &[Kind::List], &[], Kind::Nothing),
            ("sort", Sort::Method, &[Kind::List], &[], Kind::Nothing),
            ("keys", Sort::Method, &[Kind::Map], &[], Kind::List),
            ("values", Sort::Method, &[Kind::Map], &[], Kind::List),
            ("abs", Sort::Method, &[Kind::Number], &[], Kind::Number),
            ("is_even", Sort::Method, &[Kind::Number], &[], Kind::Truth),
            ("is_odd", Sort::Method, &[Kind::Number], &[], Kind::Truth),
            ("to_string", Sort::Method, &[Kind::Number, Kind::Truth], &[], Kind::Text),
        ]
    }

    #[rustfmt::skip]
    fn functions() -> &'static [Row] {
        &[
            ("min", Sort::Function, &[], &["one: int", "other: int"], Kind::Number),
            ("max", Sort::Function, &[], &["one: int", "other: int"], Kind::Number),
            ("range", Sort::Function, &[], &["from: int", "to: int"], Kind::Any),
        ]
    }

    /// Every word, in the order they are offered.
    pub fn all() -> impl Iterator<Item = Word> {
        Self::rows().map(Word)
    }

    /// The method `name`, or the word that is no method.
    #[must_use]
    pub fn named(name: &str, method: bool) -> Option<Word> {
        Self::all().find(|word| word.name() == name && (word.sort() == Sort::Method) == method)
    }

    /// Its name, which is also the id its description is kept under.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.0 .0
    }

    #[must_use]
    pub fn sort(self) -> Sort {
        self.0 .1
    }

    /// Whether it can be called on a value of this kind.
    #[must_use]
    pub fn fits(self, kind: Kind) -> bool {
        self.sort() == Sort::Method && (kind == Kind::Any || self.0 .2.contains(&kind))
    }

    /// What it takes, each as `name: kind`.
    #[must_use]
    pub fn takes(self) -> &'static [&'static str] {
        self.0 .3
    }

    #[must_use]
    pub fn gives(self) -> Kind {
        self.0 .4
    }

    #[must_use]
    pub fn is_call(self) -> bool {
        matches!(self.sort(), Sort::Method | Sort::Function)
    }

    /// The word as documentation writes it: `has(word: string) -> bool`.
    #[must_use]
    pub fn shape(self) -> String {
        match self.sort() {
            Sort::Method | Sort::Function => format!(
                "{}({}) -> {}",
                self.name(),
                self.takes().join(", "),
                self.gives().name()
            ),
            Sort::Given => format!("{}: {}", self.name(), self.gives().name()),
            _ => self.name().to_string(),
        }
    }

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
