//! `losos lsp`: the language server for what people write on a box, on stdin
//! and stdout, as an editor starts it. It reads no sign-in and calls no box.

use frames::Frames;
use languages::Languages;
use losos_lsp_core::{Message, Refusal, Server};
use serde_json::Value;

use super::Io;
use crate::i18n;
use crate::problem::{Problem, Result};

mod folder;
mod frames;
mod languages;
mod samples;

impl Io {
    /// Answers the editor until it leaves. The status is 0 when it said so
    /// first, as the protocol asks.
    pub(super) fn lsp(&mut self, chosen: bool) -> Result<u8> {
        let host = Languages::new(i18n::locale(), chosen);
        let mut server = Server::new(host, crate::VERSION);
        let failed = |error: std::io::Error| Problem::new("losos::lsp", error.to_string());
        let mut frames = Frames::new(&mut self.stdin, &mut self.out);
        while let Some(body) = frames.read().map_err(failed)? {
            let answers = match serde_json::from_slice::<Value>(&body) {
                Ok(message) => server.hear(&message),
                Err(_) => vec![Message::refusal(&Value::Null, Refusal::NotJson)],
            };
            for answer in answers {
                frames.write(&answer).map_err(failed)?;
            }
            if let Some(asked) = server.left() {
                return Ok(u8::from(!asked));
            }
        }
        Ok(1)
    }
}
