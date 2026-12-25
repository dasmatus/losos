//! The languages of the pages.

use super::Locale;
use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

impl Locale {
    #[must_use]
    pub fn all() -> [Locale; 3] {
        [Locale::En, Locale::Sk, Locale::De]
    }

    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Sk => "sk",
            Locale::De => "de",
        }
    }

    /// Each language named in itself, as the picker lists them.
    #[must_use]
    pub fn own_name(self) -> &'static str {
        match self {
            Locale::En => "English",
            Locale::Sk => "Slovenčina",
            Locale::De => "Deutsch",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Locale> {
        match code {
            "en" => Some(Locale::En),
            "sk" => Some(Locale::Sk),
            "de" => Some(Locale::De),
            _ => None,
        }
    }

    /// The first language of an `Accept-Language` header the box has, else
    /// English: what the script page's "Browser language" picks.
    #[must_use]
    pub fn from_accept_language(header: &str) -> Locale {
        let mut tags: Vec<(f32, &str)> = header
            .split(',')
            .filter_map(|part| {
                let mut bits = part.trim().split(';');
                let tag = bits.next()?.trim();
                let q = bits
                    .find_map(|b| b.trim().strip_prefix("q="))
                    .and_then(|q| q.parse::<f32>().ok())
                    .unwrap_or(1.0);
                (!tag.is_empty()).then_some((q, tag))
            })
            .collect();
        tags.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(core::cmp::Ordering::Equal));
        tags.iter()
            .find_map(|(_, tag)| {
                let base = tag.split('-').next().unwrap_or("").to_ascii_lowercase();
                Locale::from_code(&base)
            })
            .unwrap_or(Locale::En)
    }

    /// The CLDR plural category of a whole number.
    pub(super) fn plural(self, n: i64) -> &'static str {
        let n = n.unsigned_abs();
        match self {
            Locale::En | Locale::De => {
                if n == 1 {
                    "one"
                } else {
                    "other"
                }
            }
            Locale::Sk => match n {
                1 => "one",
                2..=4 => "few",
                _ => "other",
            },
        }
    }

    /// A whole number the way the script page's `toLocaleString` writes it
    /// (en-GB, sk-SK, de-DE).
    #[must_use]
    pub fn number(self, n: i64) -> String {
        let sep = match self {
            Locale::En => ",",
            Locale::Sk => "\u{a0}",
            Locale::De => ".",
        };
        let digits = n.unsigned_abs().to_string();
        // sk-SK and de-DE group four-digit numbers too; en-GB as well.
        let mut out = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push_str(sep);
            }
            out.push(c);
        }
        if n < 0 {
            format!("-{out}")
        } else {
            out
        }
    }
}
