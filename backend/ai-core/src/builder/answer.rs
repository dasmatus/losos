//! What the model answered, read into files, a name and a summary.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_widget::WidgetFile;

use super::blocks::Blocks;
use super::label::Label;
use super::{Fault, Kind, Summary};

/// What the model answered.
#[derive(Debug, Clone, PartialEq, Eq, Default, losos_fields::Fields)]
#[fields(get, take(name, summary), build)]
pub struct Answer {
    files: Vec<WidgetFile>,
    /// The `Name:` line, for an app.
    name: Option<String>,
    summary: Option<String>,
}

impl Answer {
    /// Read an answer: fenced code blocks, a `Name:` line cut to
    /// `name_chars` and a `Summary:` line. A small model drifts from the
    /// shape now and then, so this is forgiving where the meaning is plain:
    /// a block never closed runs to where the answer stops, and a block
    /// named on the line before it (`File: style.css`) is that file.
    #[must_use]
    pub fn parse(text: &str, kind: Kind, name_chars: usize) -> Answer {
        let summary = Label::value(text, "Summary")
            .or_else(|| {
                text.split_once("<summary>")
                    .map(|(_, rest)| rest.split("</summary>").next().unwrap_or(rest).to_string())
            })
            .and_then(|line| Summary::clean(&line));
        let name = match kind {
            Kind::App => {
                Label::value(text, "Name").and_then(|line| Self::clean_name(&line, name_chars))
            }
            Kind::Widget => None,
        };
        Answer {
            files: Blocks::read(text, kind),
            name,
            summary,
        }
    }

    /// An app's name, short and on one line.
    fn clean_name(raw: &str, name_chars: usize) -> Option<String> {
        let name = Summary::clean(raw)?;
        let name: String = name
            .trim_matches(['"', '\'', '.'])
            .chars()
            .take(name_chars)
            .collect();
        Some(name.trim().to_string()).filter(|name| !name.is_empty())
    }

    /// The app an answer makes: its source, or [`Fault::NoApp`].
    ///
    /// # Errors
    /// The fault to show.
    pub fn app(&self) -> Result<WidgetFile, Fault> {
        self.files
            .iter()
            .find(|file| {
                *file.name() == Kind::App.source_file() && !file.content().trim().is_empty()
            })
            .cloned()
            .ok_or(Fault::NoApp)
    }
}
