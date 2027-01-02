//! The first-time setup of a gateway that has no admin yet. Whoever can read
//! the code on its screen makes the first admin; being first on the network
//! is not enough. The code is worth nothing once there is an admin.

use alloc::format;
use alloc::string::String;

use losos_people_core::random::{NoRandom, Random};
use losos_sign_in_core::throttle::{Key, Throttle};

use crate::admins::Admins;
use crate::refusal::Refusal;

/// The code: eight letters and digits that are not mistaken for each other.
#[derive(Clone, PartialEq, Eq)]
pub struct SetupCode(String);

/// The sizes of a code.
enum Shape {
    Chars = 8,
    Half = 4,
}

impl SetupCode {
    /// The 32 characters of a code: no 0, 1, I or O.
    fn letters() -> &'static [u8; 32] {
        b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ"
    }

    /// A new code.
    ///
    /// # Errors
    /// There are no random bytes.
    pub fn fresh(random: &impl Random) -> Result<Self, NoRandom> {
        let mut bytes = [0_u8; Shape::Chars as usize];
        random.fill(&mut bytes)?;
        let letter = |byte: u8| char::from(Self::letters()[usize::from(byte % 32)]);
        Ok(Self(bytes.into_iter().map(letter).collect()))
    }

    /// The code in `text`, in either case, with or without the dash.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let code: String = text
            .chars()
            .filter(|letter| !letter.is_whitespace() && *letter != '-')
            .map(|letter| letter.to_ascii_uppercase())
            .collect();
        let shaped = code.len() == Shape::Chars as usize
            && code.bytes().all(|byte| Self::letters().contains(&byte));
        shaped.then_some(Self(code))
    }

    /// The code as the screen shows it, `ABCD-EFGH`.
    #[must_use]
    pub fn shown(&self) -> String {
        let (left, right) = self.0.split_at(Shape::Half as usize);
        format!("{left}-{right}")
    }

    /// Whether they are the same, in the same time wherever they differ.
    fn matches(&self, other: &Self) -> bool {
        let pairs = self.0.bytes().zip(other.0.bytes());
        pairs.fold(0, |differ, (mine, theirs)| differ | (mine ^ theirs)) == 0
    }
}

/// Whether the setup waits for someone, and the wrong codes so far.
#[derive(Default)]
pub struct FirstTime {
    code: Option<SetupCode>,
    throttle: Throttle,
}

impl FirstTime {
    /// Whether the gateway waits to be set up.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.code.is_some()
    }

    /// The gateway has no admin: `code` opens the setup.
    pub fn open(&mut self, code: SetupCode) {
        self.code = Some(code);
    }

    /// The gateway has an admin.
    pub fn close(&mut self) {
        self.code = None;
    }

    /// Whether `typed` is the code.
    ///
    /// # Errors
    /// It is not, the gateway is set up, or there were thirty wrong codes
    /// within two minutes, which refuses every code for five.
    pub fn check(&mut self, typed: &str, now: u64) -> Result<(), Refusal> {
        let code = self.code.as_ref().ok_or(Refusal::SetUp)?;
        let counted = [Key::Name("setup code")];
        if self.throttle.banned(&counted, now) {
            return Err(Refusal::Banned);
        }
        if SetupCode::parse(typed).is_some_and(|typed| code.matches(&typed)) {
            return Ok(());
        }
        self.throttle.fail(&counted, now);
        Err(Refusal::WrongCode)
    }
}

impl Admins {
    /// Add the first admin, from the setup.
    ///
    /// # Errors
    /// There is an admin already, or the name is not one.
    pub fn found(&mut self, name: &str, hash: String, now: u64) -> Result<(), Refusal> {
        if self.is_empty() {
            self.add(name, hash, "setup", now)
        } else {
            Err(Refusal::SetUp)
        }
    }
}

#[cfg(test)]
mod tests;
