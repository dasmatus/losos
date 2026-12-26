//! The values a card or an arrow may take: Advanced Canvas's
//! `styleAttributes` names (so the same file looks the same in Obsidian
//! with that plugin), the sides and ends JSON Canvas has, and its colours.

use serde_json::Value;

/// A `styleAttributes` key this editor writes, on a card or an arrow.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StyleKey {
    Shape,
    Border,
    TextAlign,
    Path,
    Arrow,
    Route,
}

impl StyleKey {
    pub(crate) fn parse(edge: bool, key: &str) -> Option<StyleKey> {
        match (edge, key) {
            (false, "shape") => Some(StyleKey::Shape),
            (false, "border") => Some(StyleKey::Border),
            (false, "textAlign") => Some(StyleKey::TextAlign),
            (true, "path") => Some(StyleKey::Path),
            (true, "arrow") => Some(StyleKey::Arrow),
            (true, "pathfindingMethod") => Some(StyleKey::Route),
            _ => None,
        }
    }

    /// Whether `value` is one this key may hold.
    pub(crate) fn allows(self, value: &str) -> bool {
        let values: &[&str] = match self {
            StyleKey::Shape => &[
                "pill",
                "diamond",
                "parallelogram",
                "circle",
                "predefined-process",
                "document",
                "database",
                "hexagon",
                "cloud",
                "note",
            ],
            StyleKey::Border => &["dashed", "dotted", "invisible"],
            StyleKey::TextAlign => &["center", "right"],
            StyleKey::Path => &["dotted", "short-dashed", "long-dashed"],
            StyleKey::Route => &["direct", "square", "a-star"],
            StyleKey::Arrow => &[
                "triangle",
                "triangle-outline",
                "thin-triangle",
                "halved-triangle",
                "diamond",
                "diamond-outline",
                "circle",
                "circle-outline",
                "blunt",
            ],
        };
        values.contains(&value)
    }

    /// Checks one key and value as a page sent them.
    pub(crate) fn accepts(edge: bool, key: &str, value: &Value) -> bool {
        match (StyleKey::parse(edge, key), value.as_str()) {
            (Some(k), Some(v)) => k.allows(v),
            _ => false,
        }
    }
}

/// A side of a card an arrow leaves or reaches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl Side {
    pub(crate) fn parse(name: &str) -> Option<Side> {
        match name {
            "top" => Some(Side::Top),
            "right" => Some(Side::Right),
            "bottom" => Some(Side::Bottom),
            "left" => Some(Side::Left),
            _ => None,
        }
    }
}

/// What JSON Canvas allows at an arrow's end.
pub(crate) struct End;

impl End {
    pub(crate) fn valid(name: &str) -> bool {
        matches!(name, "none" | "arrow")
    }
}

/// A colour as JSON Canvas has it: a preset "1" to "6", or "#rgb"/"#rrggbb".
pub(crate) struct Color;

impl Color {
    pub(crate) fn valid(c: &str) -> bool {
        if matches!(c, "1" | "2" | "3" | "4" | "5" | "6") {
            return true;
        }
        let Some(hex) = c.strip_prefix('#') else {
            return false;
        };
        matches!(hex.len(), 3 | 6) && hex.bytes().all(|b| b.is_ascii_hexdigit())
    }
}

/// How a group's picture fills it.
pub(crate) struct Background;

impl Background {
    pub(crate) fn valid(style: &str) -> bool {
        matches!(style, "cover" | "ratio" | "repeat")
    }
}

/// The limits a diagram keeps to.
#[derive(Clone, Copy)]
pub(crate) enum Limit {
    Nodes,
    Edges,
    UndoSteps,
    /// How much memory the undo steps may hold that no other step shares.
    UndoBytes,
    FileBytes,
    NameChars,
    LabelChars,
}

impl Limit {
    pub(crate) fn get(self) -> usize {
        match self {
            Limit::Nodes => 5000,
            Limit::Edges => 10_000,
            Limit::UndoSteps => 100,
            Limit::UndoBytes => 64 << 20,
            Limit::FileBytes => 8 << 20,
            Limit::NameChars => 60,
            Limit::LabelChars => 500,
        }
    }
}
