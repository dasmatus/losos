//! Checks on what a person sends. [`GroupName`], [`Link`], [`Outgoing`] and
//! [`Page`] are made by a check alone, so the bridge sends nothing unchecked.

use alloc::format;

use crate::{ChatRef, Error};

/// The most of each thing the bridge accepts or asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Limit {
    /// Characters in a group name.
    GroupNameChars = 64,
    /// Recent items one `/_get chat` asks for.
    MessagesPerPage = 100,
    /// Characters in an invitation, address or group link.
    LinkChars = 2048,
    /// Characters in one message.
    TextChars = 16000,
}

impl Limit {
    /// The limit as a count.
    #[must_use]
    pub const fn most(self) -> usize {
        self as usize
    }

    /// Whether `text` has at most this many characters.
    #[must_use]
    pub fn allows(self, text: &str) -> bool {
        text.chars().count() <= self.most()
    }
}

/// Text a person typed, before anything is sent to `SimpleX`.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Typed<'text>(&'text str);

/// A group name that keeps the rules.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), get)]
pub struct GroupName<'text>(&'text str);

/// A `SimpleX` link that keeps the rules.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), get)]
pub struct Link<'text>(&'text str);

/// A message to send that keeps the rules.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(parts)]
pub struct Outgoing<'text> {
    chat: ChatRef,
    text: &'text str,
}

impl<'text> Outgoing<'text> {
    /// `text` for `chat`: not empty, at most 16000 characters, no NUL.
    ///
    /// # Errors
    /// [`Error::Invalid`] with the rule broken.
    pub fn checked(chat: ChatRef, text: &'text str) -> Result<Self, Error> {
        let chat = chat.checked()?;
        Typed(text).message_text()?;
        Ok(Self { chat, text })
    }
}

/// Which messages of a conversation to read.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(parts)]
pub struct Page {
    chat: ChatRef,
    after: Option<i64>,
}

impl Page {
    /// The newest messages of `chat`; with `after`, only items after that
    /// `itemId`.
    ///
    /// # Errors
    /// [`Error::Invalid`] when either is negative.
    pub fn checked(chat: ChatRef, after: Option<i64>) -> Result<Self, Error> {
        let chat = chat.checked()?;
        if after.is_some_and(|item| item < 0) {
            return Err(Error::Invalid("after must not be negative".into()));
        }
        Ok(Self { chat, after })
    }
}

impl<'text> Typed<'text> {
    /// 1 to 64 characters, no control characters.
    ///
    /// # Errors
    /// [`Error::Invalid`] with the rule broken.
    pub fn group_name(&self) -> Result<GroupName<'text>, Error> {
        let name = self.0;
        if name.is_empty() {
            return Err(Error::Invalid("group name must not be empty".into()));
        }
        if !Limit::GroupNameChars.allows(name) {
            let most = Limit::GroupNameChars.most();
            return Err(Error::Invalid(format!(
                "group name must be at most {most} characters"
            )));
        }
        if name.chars().any(char::is_control) {
            return Err(Error::Invalid(
                "group name must not contain control characters".into(),
            ));
        }
        Ok(GroupName(name))
    }

    /// Not empty, at most 16000 characters, no NUL.
    fn message_text(&self) -> Result<(), Error> {
        let text = self.0;
        if text.is_empty() {
            return Err(Error::Invalid("text must not be empty".into()));
        }
        if !Limit::TextChars.allows(text) {
            let most = Limit::TextChars.most();
            return Err(Error::Invalid(format!(
                "text must be at most {most} characters"
            )));
        }
        if text.contains('\0') {
            return Err(Error::Invalid("text must not contain NUL".into()));
        }
        Ok(())
    }

    /// A `SimpleX` link, or the rule it breaks.
    ///
    /// # Errors
    /// [`Error::Invalid`] with the forms a link may have.
    pub fn link(&self) -> Result<Link<'text>, Error> {
        if self.is_link() {
            return Ok(Link(self.0));
        }
        Err(Error::Invalid(
            "link must be a SimpleX invitation, address or group link (https://<host>/i#..., \
             https://<host>/a#..., https://<host>/c#..., https://<host>/g#..., or simplex:/...), \
             no whitespace, at most 2048 characters"
                .into(),
        ))
    }

    /// `https://<host>/{i,a,c,g}#<data>` or `simplex:/<data>`.
    pub(crate) fn is_link(&self) -> bool {
        let link = self.0;
        if link.is_empty() || !Limit::LinkChars.allows(link) {
            return false;
        }
        if link
            .chars()
            .any(|letter| letter.is_whitespace() || letter == '\0')
        {
            return false;
        }
        if let Some(rest) = link.strip_prefix("https://") {
            let Some((host, path)) = rest.split_once('/') else {
                return false;
            };
            let bad_host = host.is_empty() || host.contains(['@', '#', '?', '\\']);
            let mut chars = path.chars();
            let kind_ok = matches!(chars.next(), Some('i' | 'a' | 'c' | 'g'));
            !bad_host && kind_ok && chars.next() == Some('#') && chars.next().is_some()
        } else if let Some(rest) = link.strip_prefix("simplex:/") {
            !rest.is_empty() && !rest.starts_with('/')
        } else {
            false
        }
    }
}
