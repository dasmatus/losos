//! What the medium installs, in the words of its screens.

/// The machine a medium makes out of a PC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Product {
    /// A LosOS box.
    #[default]
    Box,
    /// An edge gateway, whose system the medium carries.
    Gateway,
}

impl Product {
    /// Its name at the start of a sentence.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Box => "LosOS",
            Self::Gateway => "The LosOS edge gateway",
        }
    }

    /// The head of the screen while it is installed.
    pub(super) fn installing(self) -> &'static str {
        match self {
            Self::Box => "Installing LosOS",
            Self::Gateway => "Installing the LosOS edge gateway",
        }
    }

    /// What its own screen shows after the restart.
    pub(super) fn afterwards(self) -> &'static str {
        match self {
            Self::Box => "The box shows its address on this screen once it is up.",
            Self::Gateway => "The gateway shows its address and key on this screen once it is up.",
        }
    }
}

#[cfg(test)]
mod tests;
