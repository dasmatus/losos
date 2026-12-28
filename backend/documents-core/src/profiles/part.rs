//! What a moderator can take off someone else's profile.

use super::Kind;

/// One of the two pictures, or everything written on the profile page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Image(Kind),
    Accolades,
}

impl Part {
    #[must_use]
    pub fn parse(said: &str) -> Option<Part> {
        match said {
            "accolades" => Some(Part::Accolades),
            other => Kind::parse(other).map(Part::Image),
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Part::Image(kind) => kind.as_str(),
            Part::Accolades => "accolades",
        }
    }
}
