//! When a box lends its runner to the rest of the mesh.

use super::Window;

/// When this box takes other boxes' jobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lend {
    Always,
    /// Inside the compute window (`losos.cluster.computeWindow`).
    Window,
    Never,
}

impl Lend {
    #[must_use]
    pub fn parse(word: &str) -> Option<Lend> {
        match word {
            "always" => Some(Lend::Always),
            "window" => Some(Lend::Window),
            "never" => Some(Lend::Never),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Lend::Always => "always",
            Lend::Window => "window",
            Lend::Never => "never",
        }
    }

    /// The saved setting, the window when it is missing or no such word.
    #[must_use]
    pub fn saved(word: Option<&str>) -> Lend {
        word.and_then(Self::parse).unwrap_or(Lend::Window)
    }

    /// Whether it lends `minute` minutes after local midnight. A box with
    /// no window lends nothing in it.
    #[must_use]
    pub fn at(self, window: Option<Window<'_>>, minute: u32) -> bool {
        match self {
            Lend::Always => true,
            Lend::Never => false,
            Lend::Window => window.is_some_and(|window| window.holds(minute)),
        }
    }
}
