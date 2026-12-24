//! The rules every password on a box keeps, whatever its administrator adds:
//! a length, no control characters, both letter cases, a digit and a symbol.
//! No sentence here ever quotes the password: they travel to the journal,
//! D-Bus and the admin pages.

use alloc::{
    format,
    string::{String, ToString},
};

use super::Class;

/// How long a password may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum PasswordSize {
    /// The fewest characters.
    MinChars = 12,
    /// The most bytes: a cap on what a password hasher is handed.
    MaxBytes = 256,
}

impl PasswordSize {
    #[must_use]
    pub const fn size(self) -> usize {
        self as usize
    }
}

/// The rules every password keeps.
#[derive(Debug, Clone, Copy)]
pub struct Basics;

impl Basics {
    /// Whether `password` keeps them all.
    /// # Errors
    /// With a sentence that says why the password is refused.
    pub fn keep(password: &str) -> Result<(), String> {
        Self::fits(password)?;
        // A control character would end a header line early on the way to
        // LosOS Repos, and none can be typed back reliably on a phone.
        if let Some(control) = password.chars().find(|letter| letter.is_control()) {
            return Err(format!(
                "password must not contain control characters (found U+{:04X})",
                u32::from(control)
            ));
        }
        // Each kind has its own sentence, so the wizard shows the missing one.
        [Class::Lower, Class::Upper, Class::Digit, Class::Symbol]
            .into_iter()
            .find(|class| !password.chars().any(|letter| class.holds(letter)))
            .map_or(Ok(()), |missing| Err(Self::wants(missing).to_string()))
    }

    /// Counted in characters at the short end, so a passphrase in any script
    /// is measured the way its owner would count it.
    fn fits(password: &str) -> Result<(), String> {
        let chars = password.chars().count();
        let least = PasswordSize::MinChars.size();
        if chars < least {
            return Err(format!(
                "password must be at least {least} characters (got {chars})"
            ));
        }
        let most = PasswordSize::MaxBytes.size();
        if password.len() > most {
            return Err(format!("password must be at most {most} bytes"));
        }
        Ok(())
    }

    fn wants(missing: Class) -> &'static str {
        match missing {
            Class::Lower => "password must contain a lower-case letter",
            Class::Upper => "password must contain an upper-case letter",
            Class::Digit => "password must contain a digit",
            Class::Symbol => {
                "password must contain a symbol (anything that is not a letter or a digit, such as - or !)"
            }
        }
    }
}
