//! Proving an image public: its repository's tags are asked for with no
//! account. Only the answer 200 proves it; anything else keeps the service
//! from OpenCode.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

use serde_json::Value;

use super::{Image, Kept};

/// A request for the box to make, over https, with no account.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Ask {
    url: String,
    /// The token the registry gave to everyone who asked.
    token: Option<String>,
}

impl Ask {
    /// A page anyone can open.
    pub(crate) fn open(url: String) -> Self {
        Self { url, token: None }
    }
}

/// What came back.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Reply {
    /// The HTTP status, 0 when nothing answered.
    status: u16,
    /// The `WWW-Authenticate` header, empty without one.
    challenge: String,
}

impl Reply {
    /// Whether anything answered at all.
    pub(crate) fn is_heard(&self) -> bool {
        self.status != 0
    }

    pub(crate) fn is_found(&self) -> bool {
        self.status == 200
    }
}

/// The questions about one image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe<'a> {
    image: &'a Image,
    written: String,
}

impl<'a> Probe<'a> {
    #[must_use]
    pub fn of(image: &'a Image) -> Self {
        Self {
            image,
            written: format!("{}/{}", image.registry().host(), image.repository()),
        }
    }

    /// The first question: the repository's tags. A repository whose own tag
    /// is written wrong still answers.
    #[must_use]
    pub fn first(&self) -> Ask {
        Ask {
            url: format!(
                "https://{}/v2/{}/tags/list?n=1",
                self.image.registry().api(),
                self.image.repository()
            ),
            token: None,
        }
    }

    /// Where the token for everyone is, `None` when the first answer already
    /// proves the image public.
    ///
    /// # Errors
    /// The first answer rules the image out.
    pub fn token(&self, first: &Reply) -> Result<Option<Ask>, Kept> {
        if first.status != 401 {
            return self.verdict(first).map(|()| None);
        }
        let private = || Kept::NeedsAccount(self.written.clone());
        let (scheme, fields) = first.challenge.split_once(' ').ok_or_else(private)?;
        let realm = Self::field(fields, "realm").ok_or_else(private)?;
        let host = realm
            .strip_prefix("https://")
            .and_then(|rest| rest.split('/').next());
        if !scheme.eq_ignore_ascii_case("bearer")
            || host != Some(self.image.registry().token_host())
            || !realm.chars().all(Self::is_url_letter)
        {
            return Err(private());
        }
        let service = Self::field(fields, "service").unwrap_or_default();
        if !service.chars().all(Self::is_url_letter) {
            return Err(private());
        }
        Ok(Some(Ask {
            url: format!(
                "{realm}?service={service}&scope=repository:{}:pull",
                self.image.repository()
            ),
            token: None,
        }))
    }

    /// The token in a token server's answer, empty without one.
    #[must_use]
    pub fn token_in(body: &str) -> String {
        let answer: Value = serde_json::from_str(body).unwrap_or_default();
        let token = answer["token"]
            .as_str()
            .or_else(|| answer["access_token"].as_str());
        token.unwrap_or_default().to_owned()
    }

    /// The first question again, with the token everyone gets.
    ///
    /// # Errors
    /// The token is none.
    pub fn again(&self, token: &str) -> Result<Ask, Kept> {
        let fits = !token.is_empty() && token.chars().all(|letter| letter.is_ascii_graphic());
        if !fits {
            return Err(Kept::NeedsAccount(self.written.clone()));
        }
        Ok(Ask {
            token: Some(token.to_owned()),
            ..self.first()
        })
    }

    /// Whether the last answer proves the image public.
    ///
    /// # Errors
    /// It does not.
    pub fn verdict(&self, last: &Reply) -> Result<(), Kept> {
        match last.status {
            200 => Ok(()),
            401 | 403 | 404 => Err(Kept::NeedsAccount(self.written.clone())),
            _ => Err(Kept::Unproven(self.written.clone())),
        }
    }

    /// `name="value"` in a challenge.
    fn field<'text>(fields: &'text str, name: &str) -> Option<&'text str> {
        fields.split(',').find_map(|field| {
            let (key, value) = field.trim().split_once('=')?;
            (key == name).then(|| value.trim_matches('"'))
        })
    }

    fn is_url_letter(letter: char) -> bool {
        letter.is_ascii_alphanumeric() || matches!(letter, '.' | '/' | ':' | '-' | '_')
    }
}
