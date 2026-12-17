//! Checks on what a person sends, and on what `SimpleX` answers.

use serde_json::Value;

use super::{ChatRef, Error};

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

impl ChatRef {
    /// The same reference, refused when its id is negative.
    pub(super) fn checked(self) -> Result<ChatRef, Error> {
        if self.id() < 0 {
            return Err(Error::Invalid("chat id must not be negative".into()));
        }
        Ok(self)
    }
}

/// Text a person typed, before anything is sent to `SimpleX`.
pub(super) struct Typed<'text>(pub(super) &'text str);

impl Typed<'_> {
    /// 1 to 64 characters, no control characters.
    pub(super) fn group_name(&self) -> Result<(), Error> {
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
        Ok(())
    }

    /// Not empty, at most 16000 characters, no NUL.
    pub(super) fn message_text(&self) -> Result<(), Error> {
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
    pub(super) fn link(&self) -> Result<(), Error> {
        if self.is_link() {
            return Ok(());
        }
        Err(Error::Invalid(
            "link must be a SimpleX invitation, address or group link (https://<host>/i#..., \
             https://<host>/a#..., https://<host>/c#..., https://<host>/g#..., or simplex:/...), \
             no whitespace, at most 2048 characters"
                .into(),
        ))
    }

    /// `https://<host>/{i,a,c,g}#<data>` or `simplex:/<data>`.
    pub(super) fn is_link(&self) -> bool {
        let link = self.0;
        if link.is_empty() || !Limit::LinkChars.allows(link) {
            return false;
        }
        if link.chars().any(|c| c.is_whitespace() || c == '\0') {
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

/// One answer from `SimpleX`, before its type is checked.
pub(super) struct Answer(pub(super) Value);

impl Answer {
    /// The answer when its type is one of `wanted`; a typed error else.
    pub(super) fn expect(self, wanted: &[&str]) -> Result<Value, Error> {
        let actual = self.kind().to_string();
        if actual == "chatCmdError" {
            let error_type = self.refusal();
            tracing::warn!(error_type = %error_type, "super duper secure messaging: SimpleX refused");
            return Err(Error::ChatCmdError(error_type));
        }
        if wanted.contains(&actual.as_str()) {
            return Ok(self.0);
        }
        tracing::warn!(error_type = %actual, "super duper secure messaging: unexpected answer");
        Err(Error::SimpleX(actual))
    }

    /// The answer's `type`, or `unknown`.
    pub(super) fn kind(&self) -> &str {
        self.0
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
    }

    /// A `chatCmdError`'s error type, never its message.
    pub(super) fn refusal(&self) -> String {
        let chat_error = self.0.get("chatError");
        chat_error
            .and_then(|c| c.get("errorType"))
            .and_then(|e| e.get("type"))
            .and_then(Value::as_str)
            .or_else(|| {
                chat_error
                    .and_then(|c| c.get("type"))
                    .and_then(Value::as_str)
            })
            .unwrap_or("unknown")
            .to_string()
    }
}
