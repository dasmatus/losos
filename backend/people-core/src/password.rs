//! A password and the rules for one: a new one has to be long and mixed,
//! one being tried only has to be well formed. No sentence here ever quotes
//! the password: they travel to the journal, D-Bus and the admin pages.

use alloc::format;
use alloc::string::{String, ToString};
use core::fmt;

/// A password, wrapped so it cannot be printed by accident: `Debug`
/// redacts, and there is no `Display`, `Serialize` or `Deref`. Errors are
/// logged with their whole context, and a plain `String` caught up in one
/// would land in the journal or on the bus.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// Wrap a password as it is. A new password goes through
    /// [`Secret::chosen`] and one being tried through [`Secret::tried`].
    #[must_use]
    pub fn new(password: &str) -> Secret {
        Secret(password.to_string())
    }

    /// The plaintext, for hashing it or putting it in a Basic header.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// The shortest new password, in characters. A rule of the box and not
    /// only of the page, since anything holding the admin token can call it.
    #[must_use]
    pub const fn least_chars() -> usize {
        12
    }

    /// The longest password, in bytes: a cap on what a hasher is handed.
    #[must_use]
    pub const fn most_bytes() -> usize {
        256
    }

    /// Check a new password and wrap it. The wizard shows every one of these
    /// rules up front, so nobody is refused by one they did not see.
    ///
    /// # Errors
    /// With a sentence that says why the password is refused.
    pub fn chosen(password: &str) -> Result<Secret, String> {
        // Characters, not bytes, so a passphrase in a non-Latin script is
        // measured the way its owner would count it.
        let chars = password.chars().count();
        let least = Self::least_chars();
        if chars < least {
            return Err(format!(
                "password must be at least {least} characters (got {chars})"
            ));
        }
        Self::within_bytes(password)?;
        // A control character would end a header line early on the way to
        // LosOS Repos, and none can be typed back reliably on a phone.
        if let Some(control) = password.chars().find(|letter| letter.is_control()) {
            return Err(format!(
                "password must not contain control characters (found U+{:04X})",
                u32::from(control)
            ));
        }
        Self::mixed(password)?;
        Ok(Secret::new(password))
    }

    /// The three composition rules, each with its own sentence so the wizard
    /// can show the one that is missing. Unicode-aware: `Ž` is an upper-case
    /// letter and `ß` a lower-case one.
    fn mixed(password: &str) -> Result<(), String> {
        let missing = if !password.chars().any(char::is_lowercase) {
            "password must contain a lower-case letter"
        } else if !password.chars().any(char::is_uppercase) {
            "password must contain an upper-case letter"
        } else if !password.chars().any(char::is_numeric) {
            "password must contain a digit"
        } else if !password.chars().any(Self::is_symbol) {
            "password must contain a symbol (anything that is not a letter or a digit, such as - or !)"
        } else {
            return Ok(());
        };
        Err(missing.to_string())
    }

    /// A symbol for the password rule: not a letter, not a digit, not
    /// whitespace. `-`, `!`, `€` and `…` count. A space does not: it
    /// separates the words the hint recommends.
    #[must_use]
    pub fn is_symbol(letter: char) -> bool {
        !letter.is_alphanumeric() && !letter.is_whitespace()
    }

    /// Check the shape of a password someone typed to sign in: one set
    /// before [`Secret::chosen`] grew stricter must still work.
    ///
    /// # Errors
    /// With a sentence that says why it cannot be a password of this box.
    pub fn tried(password: &str) -> Result<Secret, String> {
        if password.is_empty() {
            return Err("password must not be empty".to_string());
        }
        Self::within_bytes(password)?;
        if password.chars().any(char::is_control) {
            return Err("password must not contain control characters".to_string());
        }
        Ok(Secret::new(password))
    }

    fn within_bytes(password: &str) -> Result<(), String> {
        let most = Self::most_bytes();
        if password.len() > most {
            return Err(format!("password must be at most {most} bytes"));
        }
        Ok(())
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}
