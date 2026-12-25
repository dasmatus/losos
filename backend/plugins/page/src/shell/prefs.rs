//! What a person chose for the look of the pages.

use super::{Prefs, Theme};
use crate::i18n::Locale;
use alloc::string::String;
use alloc::string::ToString;
use alloc::{format, vec};

impl Prefs {
    #[must_use]
    pub fn parse(cookie: &str) -> Prefs {
        let mut prefs = Prefs::default();
        for pair in cookie.split('&') {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            match k {
                "theme" => prefs.theme = Theme::from_code(v).unwrap_or_default(),
                "lang" => prefs.lang = Locale::from_code(v),
                "rail" => prefs.rail = v == "1",
                "off" => {
                    prefs.off = v
                        .split('.')
                        .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_lowercase()))
                        .map(str::to_string)
                        .collect();
                }
                _ => {}
            }
        }
        prefs
    }

    /// The cookie's value. Only letters, digits and `=&.`, so it needs no
    /// quoting.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut parts = vec![format!("theme={}", self.theme.code())];
        if let Some(lang) = self.lang {
            parts.push(format!("lang={}", lang.code()));
        }
        if self.rail {
            parts.push("rail=1".to_string());
        }
        if !self.off.is_empty() {
            parts.push(format!("off={}", self.off.join(".")));
        }
        parts.join("&")
    }

    #[must_use]
    pub fn is_off(&self, notice: &str) -> bool {
        self.off.iter().any(|n| n == notice)
    }
}
