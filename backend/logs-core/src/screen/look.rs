//! How a page looks to the browser that asks for it.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

use losos_page::i18n::Locale;
use losos_page::logs::PATH;
use losos_page::shell::Prefs;

/// The browser's theme, its language and the page's own address.
pub struct Look {
    prefs: Prefs,
    locale: Locale,
    here: String,
}

impl Look {
    /// `cookie` is what the browser remembers (`X-Losos-Basic-Prefs`),
    /// `languages` its `Accept-Language`, and `query` the address's.
    #[must_use]
    pub fn read(cookie: &str, languages: &str, query: &str) -> Self {
        let prefs = Prefs::parse(cookie);
        let locale = prefs
            .lang()
            .unwrap_or_else(|| Locale::from_accept_language(languages));
        let here = if query.is_empty() {
            PATH.to_owned()
        } else {
            format!("{PATH}?{query}")
        };
        Self {
            prefs,
            locale,
            here,
        }
    }

    #[must_use]
    pub fn locale(&self) -> Locale {
        self.locale
    }

    #[must_use]
    pub fn here(&self) -> &str {
        &self.here
    }

    pub(crate) fn into_prefs(self) -> Prefs {
        self.prefs
    }
}
