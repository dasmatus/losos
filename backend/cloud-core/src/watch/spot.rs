//! What a watched folder is, and what a change in it means.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

/// What a watch is watching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spot {
    /// `<root>`, where homes appear.
    Root,
    /// `<root>/<owner>`, where `files/` appears.
    Home(String),
    /// A folder of a home's files, relative to `files/`.
    Files { owner: String, path: String },
}

/// What to do about a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// Nothing the cloud keeps.
    Nothing,
    /// A home is there: watch it and scan it all.
    Home(String),
    /// A home's `files/` is there: watch it and scan it all.
    Files(String),
    /// `path` of `owner`'s files changed; `folder` is a new one to watch.
    Changed {
        owner: String,
        path: String,
        folder: bool,
    },
}

impl Spot {
    /// The name `name` in the folder `path` of a home's files.
    #[must_use]
    pub fn join(path: &str, name: &str) -> String {
        if path.is_empty() {
            name.to_owned()
        } else {
            format!("{path}/{name}")
        }
    }

    /// The folder `path` is in; a home's files are in none.
    #[must_use]
    pub fn parent(path: &str) -> Option<&str> {
        if path.is_empty() {
            None
        } else {
            Some(path.rsplit_once('/').map_or("", |(parent, _)| parent))
        }
    }

    /// Whether a folder of the root is a home. A dot name is one still
    /// being made; it arrives by a move.
    #[must_use]
    pub fn is_home(name: &str) -> bool {
        !name.starts_with('.')
    }

    /// What a change to `name` here means: `made` when the name is new,
    /// `dir` when it is a folder.
    #[must_use]
    pub fn hear(self, name: &str, made: bool, dir: bool) -> Heard {
        let folder = made && dir;
        match self {
            Spot::Root if folder && Self::is_home(name) => Heard::Home(name.to_owned()),
            Spot::Home(owner) if folder && name == "files" => Heard::Files(owner),
            Spot::Files { owner, path } => Heard::Changed {
                owner,
                path: Self::join(&path, name),
                folder,
            },
            _ => Heard::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_means_what_its_folder_is() {
        assert_eq!(
            Spot::Root.hear("eva", true, true),
            Heard::Home("eva".into())
        );
        assert_eq!(Spot::Root.hear(".eva", true, true), Heard::Nothing);
        assert_eq!(Spot::Root.hear("eva", false, true), Heard::Nothing);
        let home = Spot::Home("eva".into());
        assert_eq!(home.clone().hear("trash", true, true), Heard::Nothing);
        assert_eq!(home.hear("files", true, true), Heard::Files("eva".into()));
        let trip = Spot::Files {
            owner: "eva".into(),
            path: "Trip".into(),
        };
        assert_eq!(
            trip.hear("a.txt", true, false),
            Heard::Changed {
                owner: "eva".into(),
                path: "Trip/a.txt".into(),
                folder: false
            }
        );
    }

    #[test]
    fn the_folder_above_is_found_up_to_the_root() {
        assert_eq!(Spot::parent("a/b/c"), Some("a/b"));
        assert_eq!(Spot::parent("a"), Some(""));
        assert_eq!(Spot::parent(""), None);
        assert_eq!(Spot::join("", "a"), "a");
    }
}
