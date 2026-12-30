//! Changes to the people file that cannot be made, in words the admin
//! pages show as they are.

use alloc::string::String;
use core::error::Error;
use core::fmt;

/// Why a change was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum Refused {
    /// Nobody by that name.
    Unknown(String),
    /// The name is taken.
    Taken(String),
    /// The person who claimed the box keeps their account and their access:
    /// their files in LosOS Cloud and LosOS Repos hang off it.
    Owner(String),
    /// A person cannot remove themselves or change their own access, so
    /// nobody locks themselves out by a slip.
    Yourself,
    /// The change would leave nobody who can sign in as an administrator.
    LastAdmin,
    /// The edge gateway keeps the person out of all its boxes.
    ByGateway(String),
}

impl Refused {
    /// 404 for nobody by that name, 409 for everything else.
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Refused::Unknown(_) => 404,
            _ => 409,
        }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::Unknown(name) => write!(f, "{name} has no account"),
            Refused::Taken(name) => write!(f, "{name} already has an account"),
            Refused::Owner(name) => write!(
                f,
                "{name} owns this box; their account and access stay as they are"
            ),
            Refused::Yourself => {
                f.write_str("you cannot remove yourself or change your own access")
            }
            Refused::ByGateway(name) => write!(
                f,
                "{name} is suspended on the edge gateway, which has to let them in again"
            ),
            Refused::LastAdmin => f.write_str("the box needs at least one administrator"),
        }
    }
}

impl Error for Refused {}

/// A name a person cannot give their account, in words the Account pane
/// shows as they are (a 400).
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct BadDetails(String);

impl fmt::Display for BadDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for BadDetails {}
