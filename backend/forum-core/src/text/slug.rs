use crate::error::{Error, Result};
use alloc::{
    format,
    string::{String, ToString},
};

/// The part of an address a title turns into.
pub struct Slug;

impl Slug {
    /// A slug: lowercase letters, digits and single dashes, 1 to 64 long.
    #[must_use]
    pub fn is_ok(slug: &str) -> bool {
        !slug.is_empty()
            && slug.len() <= 64
            && slug
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            && !slug.starts_with('-')
            && !slug.ends_with('-')
            && !slug.contains("--")
    }

    /// A slug made from a title: what is left after everything but letters and
    /// digits turns into single dashes.
    #[must_use]
    pub fn from_title(title: &str) -> String {
        let mut out = String::new();
        for letter in title.chars().flat_map(char::to_lowercase) {
            let letter = match letter {
                'á' | 'ä' | 'à' | 'â' => 'a',
                'č' | 'ç' => 'c',
                'ď' => 'd',
                'é' | 'ě' | 'è' | 'ê' | 'ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' => 'i',
                'ĺ' | 'ľ' => 'l',
                'ň' | 'ñ' => 'n',
                'ó' | 'ô' | 'ö' | 'ò' => 'o',
                'ŕ' | 'ř' => 'r',
                'š' | 'ß' => 's',
                'ť' => 't',
                'ú' | 'ů' | 'ü' | 'ù' => 'u',
                'ý' => 'y',
                'ž' => 'z',
                other => other,
            };
            if letter.is_ascii_alphanumeric() {
                out.push(letter);
            } else if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            if out.len() >= 64 {
                break;
            }
        }
        let out = out.trim_end_matches('-').to_string();
        if out.is_empty() {
            "post".to_string()
        } else {
            out
        }
    }

    /// The address a writer asked for; `None` when they left it to the box.
    /// # Errors
    /// When what they asked for is not a slug.
    pub fn wanted(slug: Option<&str>) -> Result<Option<String>> {
        match slug.filter(|text| !text.is_empty()) {
            Some(text) if Slug::is_ok(text) => Ok(Some(text.to_string())),
            Some(_) => Err(Error::Invalid(
                "an address is lowercase letters, digits and dashes".into(),
            )),
            None => Ok(None),
        }
    }

    /// The `n`th address to try for `base`, counted from 1: itself, then
    /// `<base>-2` and on.
    #[must_use]
    pub fn numbered(base: &str, n: usize) -> String {
        if n == 1 {
            base.to_string()
        } else {
            format!("{base}-{n}")
        }
    }
}

#[test]
fn slugs() {
    assert!(Slug::is_ok("a-b-1"));
    assert!(!Slug::is_ok("-a") && !Slug::is_ok("a--b") && !Slug::is_ok("A") && !Slug::is_ok(""));
    assert_eq!(
        Slug::from_title("  Čo je nové? Všetko!  "),
        "co-je-nove-vsetko"
    );
    assert_eq!(Slug::from_title("!!!"), "post");
}

#[test]
fn an_address_is_the_writers_or_the_next_free_one() {
    assert_eq!(Slug::wanted(None), Ok(None));
    assert_eq!(Slug::wanted(Some("")), Ok(None));
    assert_eq!(Slug::wanted(Some("hello")), Ok(Some("hello".into())));
    assert!(matches!(
        Slug::wanted(Some("Bad Slug")),
        Err(Error::Invalid(_))
    ));
    assert_eq!(Slug::numbered("hello", 1), "hello");
    assert_eq!(Slug::numbered("hello", 2), "hello-2");
}
