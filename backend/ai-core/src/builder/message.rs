//! The request as the model reads it.

use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;

use super::{Kind, Request};

impl Request {
    /// The request the way the prompt's worked examples put it: the owner's
    /// words, the widget or app to change when there is one, and the
    /// language to write in.
    #[must_use]
    pub fn message(&self) -> String {
        let lang = Self::language(self.lang()).unwrap_or("English");
        let noun = self.kind().noun();
        let mut text = format!("{}\n", self.prompt());
        if let Some(base) = self.base() {
            let _ = write!(
                text,
                "\nChange this {noun}, the one the owner has now, and keep what the request does not ask to change. Answer with the whole changed {noun}.\n\n"
            );
            let named = base.len() > 1;
            for file in base {
                // The names are checked (`is_file_name`), so they need no quoting.
                if named {
                    let _ = writeln!(text, "File: {}", file.name());
                }
                let _ = writeln!(
                    text,
                    "```{}\n{}\n```",
                    Self::fence_language(file.name()),
                    file.content().trim_end()
                );
            }
        }
        let _ = match self.kind() {
            Kind::Widget => write!(text, "\nWrite the summary in {lang}."),
            Kind::App => write!(text, "\nWrite the app's words and the summary in {lang}."),
        };
        text
    }

    /// The fence a file is shown in, by its name.
    fn fence_language(name: &str) -> &'static str {
        match name.rsplit('.').next() {
            Some("jsx") => "jsx",
            Some("css") => "css",
            Some("js" | "mjs") => "js",
            Some("json") => "json",
            Some("svg") => "svg",
            Some("md") => "md",
            Some("txt") => "text",
            _ => "html",
        }
    }
}
