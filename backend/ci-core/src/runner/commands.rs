//! What a step says back to the runner: workflow commands in its output
//! (`::add-mask::`, `::set-output`, `::group::` ...) and the files of the
//! file commands (`$GITHUB_ENV`, `$GITHUB_OUTPUT`, `$GITHUB_PATH`,
//! `$GITHUB_STATE`, `$GITHUB_STEP_SUMMARY`), in GitHub's formats.

mod files;
mod masks;

pub use files::Pairs;
pub use masks::Masks;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};

/// What one line of output asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// An ordinary line, to the log as it is.
    Line(String),
    Mask(String),
    Output(String, String),
    State(String, String),
    Group(String),
    EndGroup,
    /// error, warning or notice, with its message.
    Annotation(&'static str, String),
    Debug(String),
    /// A command GitHub switched off, or one LosOS does not have.
    Ignored(String),
}

impl Command {
    /// The log line the command leaves, with `masks` hidden. A new mask
    /// joins them first.
    pub fn log_line(&self, masks: &mut Masks) -> Option<String> {
        match self {
            Command::Line(line) => Some(masks.hide(line)),
            Command::Mask(secret) => {
                masks.add(secret);
                None
            }
            Command::Group(title) => Some(format!("##[group]{}", masks.hide(title))),
            Command::EndGroup => Some("##[endgroup]".to_string()),
            Command::Annotation(kind, message) => {
                Some(format!("##[{kind}]{}", masks.hide(message)))
            }
            Command::Ignored(why) if !why.is_empty() => Some(format!("##[warning]{why}")),
            _ => None,
        }
    }
}

/// Reads output lines one at a time, honouring `::stop-commands::`.
#[derive(Debug, Default)]
pub struct Parser {
    stopped: Option<String>,
}

impl Parser {
    /// GitHub's escaping of command data and properties.
    fn unescape(text: &str, property: bool) -> String {
        let mut out = text.replace("%0D", "\r").replace("%0A", "\n");
        if property {
            out = out.replace("%3A", ":").replace("%2C", ",");
        }
        out.replace("%25", "%")
    }

    /// The `key=value,key=value` of a command.
    fn properties(text: &str) -> BTreeMap<String, String> {
        text.split(',')
            .filter_map(|pair| pair.split_once('='))
            .map(|(key, value)| (key.trim().to_string(), Self::unescape(value.trim(), true)))
            .collect()
    }

    pub fn line(&mut self, line: &str) -> Command {
        let trimmed = line.trim_start();
        if let Some(token) = &self.stopped {
            if trimmed == format!("::{token}::") {
                self.stopped = None;
                return Command::Ignored(String::new());
            }
            return Command::Line(line.to_string());
        }
        let Some((head, data)) = trimmed
            .strip_prefix("::")
            .and_then(|rest| rest.split_once("::"))
        else {
            return Command::Line(line.to_string());
        };
        let (name, properties) = head.split_once(' ').unwrap_or((head, ""));
        let mut properties = Self::properties(properties);
        let data = Self::unescape(data, false);
        match name {
            "add-mask" => Command::Mask(data),
            "set-output" => match properties.remove("name") {
                Some(output) => Command::Output(output, data),
                None => Command::Line(line.to_string()),
            },
            "save-state" => match properties.remove("name") {
                Some(state) => Command::State(state, data),
                None => Command::Line(line.to_string()),
            },
            "group" => Command::Group(data),
            "endgroup" => Command::EndGroup,
            "error" => Command::Annotation("error", data),
            "warning" => Command::Annotation("warning", data),
            "notice" => Command::Annotation("notice", data),
            "debug" => Command::Debug(data),
            "stop-commands" => {
                self.stopped = Some(data);
                Command::Ignored(String::new())
            }
            "set-env" | "add-path" => Command::Ignored(format!(
                "::{name}:: is switched off, as on GitHub; write to $GITHUB_{} instead",
                if name == "set-env" { "ENV" } else { "PATH" }
            )),
            "echo" => Command::Ignored(String::new()),
            _ => Command::Line(line.to_string()),
        }
    }
}

#[cfg(test)]
mod tests;
