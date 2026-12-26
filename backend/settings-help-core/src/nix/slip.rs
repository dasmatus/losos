//! What can be wrong in a file of settings, by the sentence it is told with.

use losos_state_core::overrides::ShapeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slip {
    /// The file is not one attribute set.
    Set,
    /// Something that is not a setting.
    Statement,
    /// No option of this name.
    Unknown,
    /// Set at install time or by the flake.
    Fixed,
    /// Has no editor: a package, a path or an attribute set.
    Opaque,
    /// Set once already.
    Twice,
    /// No `=` after the name.
    Equals,
    /// Nothing after the `=`.
    Value,
    Semicolon,
    Quote,
    Interpolation,
    Bool,
    Text,
    List,
    /// `/* */` or `''`.
    Syntax,
    /// A value that spans lines.
    Lines,
}

impl Slip {
    pub(crate) fn all() -> [Slip; 16] {
        [
            Slip::Set,
            Slip::Statement,
            Slip::Unknown,
            Slip::Fixed,
            Slip::Opaque,
            Slip::Twice,
            Slip::Equals,
            Slip::Value,
            Slip::Semicolon,
            Slip::Quote,
            Slip::Interpolation,
            Slip::Bool,
            Slip::Text,
            Slip::List,
            Slip::Syntax,
            Slip::Lines,
        ]
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Slip::Set => "settingsHelp.nix.set",
            Slip::Statement => "settingsHelp.nix.statement",
            Slip::Unknown => "settingsHelp.nix.unknown",
            Slip::Fixed => "settingsHelp.nix.fixed",
            Slip::Opaque => "settingsHelp.nix.opaque",
            Slip::Twice => "settingsHelp.nix.twice",
            Slip::Equals => "settingsHelp.nix.equals",
            Slip::Value => "settingsHelp.nix.value",
            Slip::Semicolon => "settingsHelp.nix.semicolon",
            Slip::Quote => "settingsHelp.nix.quote",
            Slip::Interpolation => "settingsHelp.nix.interpolation",
            Slip::Bool => "settingsHelp.nix.bool",
            Slip::Text => "settingsHelp.nix.text",
            Slip::List => "settingsHelp.nix.list",
            Slip::Syntax => "settingsHelp.nix.syntax",
            Slip::Lines => "settingsHelp.nix.lines",
        }
    }

    /// What lososd's own check of the whole file found.
    pub(super) fn of(shape: ShapeError) -> Slip {
        match shape {
            ShapeError::Module => Slip::Set,
            ShapeError::Syntax | ShapeError::LineEnd => Slip::Syntax,
            ShapeError::Statement | ShapeError::Literal => Slip::Statement,
            ShapeError::Interpolation => Slip::Interpolation,
            ShapeError::Multiline => Slip::Lines,
        }
    }
}
