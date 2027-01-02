//! Why an admin was not let in, or a change to the admins was not made.

use alloc::string::String;
use core::fmt;

/// A refusal, with the sentence for the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The name, the password or the code is wrong; never which.
    Wrong,
    /// The setup code is not the one on the gateway's screen.
    WrongCode,
    /// The gateway has its first admin already.
    SetUp,
    /// Too many wrong tries.
    Banned,
    /// The password was given too long ago.
    Late,
    /// No admin has that name.
    Unknown(String),
    /// Nobody on the boxes has that name.
    NoPerson(String),
    /// The change breaks a rule for names or passwords.
    Rule(String),
    /// The gateway has no random bytes.
    NoRandom,
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wrong => out.write_str("the name, the password or the code is wrong"),
            Self::WrongCode => out.write_str("that is not the code on the gateway's screen"),
            Self::SetUp => out.write_str("this gateway is set up already; sign in"),
            Self::Banned => out.write_str("too many wrong tries; wait five minutes"),
            Self::Late => out.write_str("too much time passed; sign in again"),
            Self::Unknown(name) => write!(out, "no admin of this gateway is called {name}"),
            Self::NoPerson(name) => write!(out, "{name} has no account"),
            Self::Rule(why) => out.write_str(why),
            Self::NoRandom => out.write_str("the gateway could not make a secret"),
        }
    }
}

impl core::error::Error for Refusal {}
