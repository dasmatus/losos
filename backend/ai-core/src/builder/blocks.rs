//! The files in an answer: its fenced code blocks, or its `<file>` tags.

use alloc::string::ToString;
use alloc::vec::Vec;

use losos_widget::WidgetFile;

use super::label::Label;
use super::Kind;

/// The files read so far, in the order the answer gives them.
#[derive(Debug, Default)]
pub(crate) struct Blocks {
    pub(crate) files: Vec<WidgetFile>,
}

impl Blocks {
    /// The files of `text`: its `<file name="…">` tags, the shape the
    /// builder once asked for, or its fenced blocks when it has none.
    pub(crate) fn read(text: &str, kind: Kind) -> Vec<WidgetFile> {
        let mut blocks = Blocks::default();
        blocks.read_tags(text);
        if blocks.files.is_empty() {
            blocks.read_fences(text, kind);
        }
        blocks.files
    }

    fn put(&mut self, name: &str, content: &str) {
        match self.files.iter_mut().find(|file| file.name == name) {
            // A name given twice: the later one is the model's correction.
            Some(same) => same.content = content.to_string(),
            None => self.files.push(WidgetFile {
                name: name.to_string(),
                content: content.to_string(),
            }),
        }
    }

    fn read_tags(&mut self, text: &str) {
        let mut rest = text;
        while let Some(start) = rest.find("<file") {
            let after = &rest[start..];
            let Some(open_end) = after.find('>') else {
                break;
            };
            let tag = &after[..open_end];
            let body = &after[open_end + 1..];
            let (content, next) = match body.find("</file>") {
                Some(end) => (&body[..end], &body[end + "</file>".len()..]),
                None => (body.split("<summary>").next().unwrap_or(body), ""),
            };
            if let Some(name) = Label::attribute(tag, "name") {
                let content = content.strip_prefix('\n').unwrap_or(content);
                let content = content.strip_suffix('\n').unwrap_or(content);
                self.put(name, Self::strip_fence(content));
            }
            rest = next;
        }
    }

    fn read_fences(&mut self, text: &str, kind: Kind) {
        let mut rest = text;
        while let Some(at) = rest.find("```") {
            let before = &rest[..at];
            let after = &rest[at + 3..];
            let (language, body) = after.split_once('\n').unwrap_or((after, ""));
            let (content, next) = match body.find("```") {
                Some(end) => (&body[..end], &body[end + 3..]),
                None => (body, ""),
            };
            let name = Label::file_before(before)
                .or_else(|| Self::file_for_fence(kind, language).map(str::to_string));
            if let Some(name) = name {
                self.put(&name, content.trim_end());
            }
            rest = next;
        }
    }

    /// The file a fenced block with no name is, by the fence's language.
    fn file_for_fence(kind: Kind, language: &str) -> Option<&'static str> {
        let language = language.trim().to_ascii_lowercase();
        let own = match kind {
            Kind::Widget => matches!(language.as_str(), "html" | "htm" | ""),
            Kind::App => matches!(
                language.as_str(),
                "jsx" | "js" | "javascript" | "tsx" | "react" | ""
            ),
        };
        own.then(|| kind.source_file())
    }

    /// A file a model wrapped in a Markdown fence inside the tag, unwrapped.
    fn strip_fence(content: &str) -> &str {
        let trimmed = content.trim();
        if let Some(open) = trimmed.strip_prefix("```") {
            let body = open.split_once('\n').map_or("", |(_, body)| body);
            return body.strip_suffix("```").unwrap_or(body).trim_end();
        }
        content
    }
}
