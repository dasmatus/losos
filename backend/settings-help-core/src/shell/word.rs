//! The words a command can start with, and the variables it is given.

use alloc::{format, string::String};

use losos_editor_core::{Offer, Sort};

mod names;

pub(crate) use names::Word;

/// How a word is written, as documentation has it and as a snippet.
type Written = (&'static str, &'static str);

impl Word {
    /// The key of what it does.
    pub(crate) fn key(self) -> String {
        format!("settingsHelp.sh.{}", self.name())
    }

    pub(super) fn shape(self) -> &'static str {
        self.written().0
    }

    fn sort(self) -> Sort {
        if self <= Word::Esac {
            Sort::Keyword
        } else {
            Sort::Function
        }
    }

    pub(super) fn offer(self) -> Offer {
        Offer::build()
            .name(self.name().into())
            .sort(self.sort())
            .shape(self.shape().into())
            .snippet(self.written().1.into())
            .about(Some(self.key()))
            .done()
    }

    fn written(self) -> Written {
        match self {
            Word::If => (
                "if test; then command; fi",
                "if ${1:test}; then ${2:command}; fi",
            ),
            Word::Then => ("then command", "then "),
            Word::Elif => (
                "elif test; then command",
                "elif ${1:test}; then ${2:command}",
            ),
            Word::Else => ("else command", "else "),
            Word::Fi => ("fi", "fi"),
            Word::For => (
                "for name in words; do command; done",
                "for ${1:name} in ${2:words}; do ${3:command}; done",
            ),
            Word::In => ("in words", "in "),
            Word::While => (
                "while test; do command; done",
                "while ${1:test}; do ${2:command}; done",
            ),
            Word::Until => (
                "until test; do command; done",
                "until ${1:test}; do ${2:command}; done",
            ),
            Word::Do => ("do command", "do "),
            Word::Done => ("done", "done"),
            Word::Case => (
                "case word in pattern) command;; esac",
                "case ${1:word} in ${2:pattern}) ${3:command};; esac",
            ),
            Word::Esac => ("esac", "esac"),
            Word::Echo => ("echo text", "echo "),
            Word::Printf => ("printf format values", "printf '${1:%s}' "),
            Word::Cd => ("cd folder", "cd "),
            Word::Pwd => ("pwd", "pwd"),
            Word::Exit => ("exit code", "exit "),
            Word::Export => ("export NAME=value", "export ${1:NAME}=${2:value}"),
            Word::Read => ("read name", "read "),
            Word::Set => ("set -eu", "set -${1:eu}"),
            Word::Shift => ("shift", "shift"),
            Word::Test => ("test expression", "test "),
            Word::Trap => ("trap command EXIT", "trap '${1:command}' ${2:EXIT}"),
            Word::Unset => ("unset name", "unset "),
            Word::Wait => ("wait", "wait"),
            Word::Cat => ("cat files", "cat "),
            Word::Ls => ("ls folder", "ls "),
            Word::Cp => ("cp from to", "cp "),
            Word::Mv => ("mv from to", "mv "),
            Word::Rm => ("rm files", "rm "),
            Word::Mkdir => ("mkdir folder", "mkdir -p "),
            Word::Grep => ("grep pattern files", "grep "),
            Word::Sed => ("sed script files", "sed '${1:s/old/new/g}' "),
            Word::Awk => ("awk program files", "awk '${1:program}' "),
            Word::Find => ("find folder tests", "find "),
            Word::Sort => ("sort files", "sort "),
            Word::Uniq => ("uniq", "uniq "),
            Word::Head => ("head -n lines files", "head -n ${1:10} "),
            Word::Tail => ("tail -n lines files", "tail -n ${1:10} "),
            Word::Wc => ("wc -l files", "wc -l "),
            Word::Cut => ("cut -d sign -f columns", "cut -d '${1:,}' -f ${2:1} "),
            Word::Tr => ("tr from to", "tr '${1:a-z}' '${2:A-Z}'"),
            Word::Xargs => ("xargs command", "xargs "),
            Word::Sleep => ("sleep seconds", "sleep "),
            Word::Date => ("date +format", "date "),
            Word::Env => ("env", "env "),
            Word::True => ("true", "true"),
            Word::False => ("false", "false"),
        }
    }
}

/// A variable every job has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Given {
    Home,
    Path,
    Pwd,
}

impl Given {
    pub(crate) fn all() -> [Given; 3] {
        [Given::Home, Given::Path, Given::Pwd]
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Given::Home => "HOME",
            Given::Path => "PATH",
            Given::Pwd => "PWD",
        }
    }

    pub(crate) fn key(self) -> String {
        format!("settingsHelp.sh.{}", self.name())
    }

    pub(super) fn offer(self) -> Offer {
        Offer::build()
            .name(self.name().into())
            .sort(Sort::Given)
            .shape(self.name().into())
            .snippet(self.name().into())
            .about(Some(self.key()))
            .done()
    }
}
