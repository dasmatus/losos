//! What a command says under `--json`: one object per line on stdout, for
//! a program that runs `losos` (the `LosOS` app) instead of a person.

use std::io::Write as _;

use serde::{Deserialize, Serialize};

use super::Io;
use crate::agents::Found;
use crate::problem::Problem;
use crate::sync::Status;
use crate::tr;

/// One line of `--json`. Text no other event carries is a [`Event::Line`].
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "event",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Event {
    /// The person has to open `link` and allow `code`.
    Approve {
        link: String,
        code: String,
    },
    /// `name` is signed in to the box at `url`.
    SignedIn {
        url: String,
        name: String,
        role: String,
    },
    /// The access token `losos auth token` hands over.
    Token {
        token: String,
    },
    /// This computer reaches `service` as `user` now.
    SetUp {
        service: String,
        location: String,
        user: String,
        device: String,
    },
    /// An AI tool on this computer.
    Tool {
        id: String,
        name: String,
        installed: bool,
        can_install: bool,
    },
    /// The companion went into the tool.
    Installed {
        id: String,
    },
    /// How `losos sync` is doing.
    Sync(Status),
    Problem {
        code: String,
        message: String,
        help: Option<String>,
    },
    Line {
        text: String,
    },
}

impl From<&Problem> for Event {
    fn from(problem: &Problem) -> Event {
        Event::Problem {
            code: problem.code().to_string(),
            message: problem.message().clone(),
            help: problem.hint().map(str::to_string),
        }
    }
}

impl Io {
    /// Whether `--json` asked for events instead of text.
    pub(super) fn json(&self) -> bool {
        self.env.get("LOSOS_JSON").is_some_and(|v| v == "1")
    }

    /// `--json`, kept where every command can read it.
    pub(super) fn speak_json(&mut self) {
        self.env.insert("LOSOS_JSON".into(), "1".into());
    }

    /// Write `event` as one line, at once, so the reader can act on it
    /// while the command still runs.
    pub(super) fn event(&mut self, event: &Event) {
        if let Ok(line) = serde_json::to_string(event) {
            let _ = writeln!(self.out, "{line}");
            let _ = self.out.flush();
        }
    }

    /// `event` under `--json`, `text` otherwise.
    pub(super) fn tell(&mut self, event: &Event, text: impl AsRef<str>) {
        if self.json() {
            self.event(event);
        } else {
            self.line(text);
        }
    }

    pub(super) fn line(&mut self, text: impl AsRef<str>) {
        if self.json() {
            self.event(&Event::Line {
                text: text.as_ref().to_string(),
            });
        } else {
            let _ = writeln!(self.out, "{}", text.as_ref());
        }
    }

    /// Where to approve a device code: `heading`, the link and the code.
    pub(super) fn ask_approval(&mut self, heading: &str, link: &str, code: &str) {
        if self.json() {
            self.event(&Event::Approve {
                link: link.to_string(),
                code: code.to_string(),
            });
            return;
        }
        self.line(heading);
        self.line(format!("  {link}"));
        self.line(tr!("tui.agents.signInCode", code = code));
    }

    /// The AI tools found, one event each.
    pub(super) fn tool_events(&mut self, found: &[Found]) -> u8 {
        for f in found {
            self.event(&Event::Tool {
                id: f.tool().id().to_string(),
                name: f.tool().name().to_string(),
                installed: f.installed(),
                can_install: f.can_install(),
            });
        }
        0
    }
}
