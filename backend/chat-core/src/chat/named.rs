//! Who an account is for, and what it is called.

/// Someone or something with an account: its sign-in name, and the display
/// name it has, which may be empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Named<'a> {
    pub name: &'a str,
    pub display_name: &'a str,
}

impl<'a> Named<'a> {
    /// What it is called in chat: the display name, or the name.
    #[must_use]
    pub fn shown(&self) -> &'a str {
        match self.display_name.trim() {
            "" => self.name,
            shown => shown,
        }
    }
}

/// The box's own account that posts into repository rooms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bot {
    /// LosOS Repos's.
    Repos,
}

impl Bot {
    /// Its sign-in name, which no person may take.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Bot::Repos => "losos-repos",
        }
    }

    /// The account with its display name.
    #[must_use]
    pub fn named(self) -> Named<'static> {
        Named {
            name: self.name(),
            display_name: match self {
                Bot::Repos => "LosOS Repos",
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Bot, Named};

    #[test]
    fn an_empty_display_name_falls_back_to_the_name() {
        let shown = |display_name| {
            let name = "eva";
            Named { name, display_name }.shown()
        };
        assert_eq!(shown("  Eva "), "Eva");
        assert_eq!(shown("  "), "eva");
        assert_eq!(Bot::Repos.named().shown(), "LosOS Repos");
    }
}
