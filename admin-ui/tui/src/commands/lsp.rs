//! `losos lsp`: the language server for a box's own password rules, on stdin
//! and stdout, as an editor starts it. It reads no sign-in and calls no box.

use frames::Frames;
use losos_password_rules_core::Word;
use losos_password_rules_lsp_core::{Meanings, Message, Refusal, Server};
use serde_json::Value;

use super::Io;
use crate::i18n::{self, Locale};
use crate::problem::{Problem, Result};

mod frames;

/// The descriptions the admin pages show, in the person's language.
struct Descriptions {
    locale: Locale,
    /// `--lang` was given, which the editor's own language does not change.
    chosen: bool,
}

impl Meanings for Descriptions {
    fn meaning(&self, word: Word) -> String {
        let key = format!("passwordRules.word.{}", word.name());
        i18n::template(&key, &[], self.locale)
    }

    fn speak(&mut self, locale: &str) {
        if !self.chosen {
            let current = self.locale.code().to_string();
            self.locale = Locale::detect(Some(locale), |_| Some(current.clone()));
        }
    }
}

impl Io {
    /// Answers the editor until it leaves. The status is 0 when it said so
    /// first, as the protocol asks.
    pub(super) fn lsp(&mut self, chosen: bool) -> Result<u8> {
        let locale = i18n::locale();
        let mut server = Server::new(Descriptions { locale, chosen }, crate::VERSION);
        let failed = |error: std::io::Error| Problem::new("losos::lsp", error.to_string());
        let now = || u64::try_from(losos_access::now_secs()).unwrap_or_default();
        let mut frames = Frames::new(&mut self.stdin, &mut self.out);
        while let Some(body) = frames.read().map_err(failed)? {
            let answers = match serde_json::from_slice::<Value>(&body) {
                Ok(message) => server.hear(&message, now()),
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
