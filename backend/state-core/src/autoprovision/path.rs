//! What lies where on the mirror, and the record of one box.

use alloc::format;
use alloc::string::String;

/// The fixed names on the mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorPath {
    /// The branch everything is on.
    Branch,
    /// The directory with one record per provisioned box.
    Boxes,
    /// The mesh's settings, at the same path as in the box's own tree.
    Overrides,
    /// The box's machine facts, at the same path as in its own tree.
    Target,
}

impl MirrorPath {
    /// The name or the path, relative to the repository.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            MirrorPath::Branch => "provision",
            MirrorPath::Boxes => "boxes",
            MirrorPath::Overrides => "modules/overrides.nix",
            MirrorPath::Target => "modules/install-target.nix",
        }
    }
}

/// The record one provisioned box leaves on the mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Record<'a> {
    /// The box's name ([`super::BoxName`]).
    name: &'a str,
}

impl Record<'_> {
    /// Its two files, machine facts first. A record is only one box's facts;
    /// the shared half is [`MirrorPath::Overrides`].
    #[must_use]
    pub fn paths(self) -> [String; 2] {
        let file = |file: &str| format!("{}/{}/{file}", MirrorPath::Boxes.as_str(), self.name);
        [file("install-target.nix"), file("overrides.nix")]
    }

    /// The subject and body of the commit that adds it.
    #[must_use]
    pub fn message(self) -> (String, String) {
        let name = self.name;
        (
            format!("autoprovision: {name} provisioned from the netboot image"),
            format!(
                "Provisioned: {name}\nThe box's own {} rides the record, as installed.",
                MirrorPath::Overrides.as_str()
            ),
        )
    }
}
