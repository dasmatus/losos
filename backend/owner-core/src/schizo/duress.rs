//! What a duress code may be.

/// How long a duress code may be, in characters. `GrapheneOS` asks for a
/// PIN at least as long as the device's own; six is the floor its lock
/// screen sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuressLength {
    Shortest,
    Longest,
}

impl DuressLength {
    #[must_use]
    pub fn chars(self) -> usize {
        match self {
            DuressLength::Shortest => 6,
            DuressLength::Longest => 128,
        }
    }
}

/// Why a change was refused, in words the page can show.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Refused {
    #[error(
        "the duress code must be {} to {} characters long",
        DuressLength::Shortest.chars(),
        DuressLength::Longest.chars()
    )]
    DuressLength,
    #[error("the duress code cannot be the owner's password")]
    DuressIsPassword,
    #[error("the full form needs a duress code")]
    DuressMissing,
}

impl Refused {
    /// The HTTP status it is answered with.
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Refused::DuressLength | Refused::DuressIsPassword | Refused::DuressMissing => 400,
        }
    }
}

/// The check of a duress code before it is hashed.
pub struct Duress;

impl Duress {
    /// The code to hash for the full form, `None` without it. It may not be
    /// the owner's password (`is_password`): typing that under duress must
    /// log them in, not wipe everything.
    /// # Errors
    /// The [`Refused`] that stops the change.
    pub fn wanted(
        full: bool,
        code: Option<&str>,
        is_password: impl FnOnce() -> bool,
    ) -> Result<Option<&str>, Refused> {
        if !full {
            return Ok(None);
        }
        let code = code.ok_or(Refused::DuressMissing)?;
        let allowed = DuressLength::Shortest.chars()..=DuressLength::Longest.chars();
        if !allowed.contains(&code.chars().count()) {
            return Err(Refused::DuressLength);
        }
        if is_password() {
            return Err(Refused::DuressIsPassword);
        }
        Ok(Some(code))
    }
}
