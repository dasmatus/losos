//! Why a call was refused. Each one goes to the page as `{"error": code}`
//! and the page says it in the reader's language (`dg.err.<code>`).

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fail {
    NotReadable,
    NoSuchCard,
    NoSuchArrow,
    NeedsPlace,
    NeedsSize,
    FullOfCards,
    FullOfArrows,
    NoSuchKind,
    FileNeedsFile,
    LinkNeedsAddress,
    TooLong,
    NotAColor,
    NoSuchStyle,
    NoSuchSide,
    NoSuchEnd,
    SameCard,
    NothingToUndo,
    NothingToRedo,
    NothingToDelete,
    NothingToCopy,
    NothingToPaste,
    PickTwo,
    PickCards,
    NoSuchAlignment,
    NoSuchTemplate,
    NeedsName,
    NameTooLong,
    TooBig,
    NotACanvas,
}

impl Fail {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Fail::NotReadable => "notReadable",
            Fail::NoSuchCard => "noSuchCard",
            Fail::NoSuchArrow => "noSuchArrow",
            Fail::NeedsPlace => "needsPlace",
            Fail::NeedsSize => "needsSize",
            Fail::FullOfCards => "fullOfCards",
            Fail::FullOfArrows => "fullOfArrows",
            Fail::NoSuchKind => "noSuchKind",
            Fail::FileNeedsFile => "fileNeedsFile",
            Fail::LinkNeedsAddress => "linkNeedsAddress",
            Fail::TooLong => "tooLong",
            Fail::NotAColor => "notAColor",
            Fail::NoSuchStyle => "noSuchStyle",
            Fail::NoSuchSide => "noSuchSide",
            Fail::NoSuchEnd => "noSuchEnd",
            Fail::SameCard => "sameCard",
            Fail::NothingToUndo => "nothingToUndo",
            Fail::NothingToRedo => "nothingToRedo",
            Fail::NothingToDelete => "nothingToDelete",
            Fail::NothingToCopy => "nothingToCopy",
            Fail::NothingToPaste => "nothingToPaste",
            Fail::PickTwo => "pickTwo",
            Fail::PickCards => "pickCards",
            Fail::NoSuchAlignment => "noSuchAlignment",
            Fail::NoSuchTemplate => "noSuchTemplate",
            Fail::NeedsName => "needsName",
            Fail::NameTooLong => "nameTooLong",
            Fail::TooBig => "tooBig",
            Fail::NotACanvas => "notACanvas",
        }
    }

    pub(crate) fn json(self) -> Value {
        json!({ "error": self.code() })
    }
}

/// An answer for the page: the value, or the refusal as JSON.
pub(crate) trait Answer {
    fn answer(self) -> Value;
}

impl Answer for Result<Value, Fail> {
    fn answer(self) -> Value {
        self.unwrap_or_else(Fail::json)
    }
}
