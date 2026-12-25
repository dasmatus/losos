//! In which order changed paths are sent.

use crate::FilePath;

/// The order of one batch of changes. Somebody may read the folder while
/// they arrive, so whatever names another file comes after it: git's
/// objects before its refs, and those before HEAD and the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Order {
    /// Gone, and its place is taken by something else below.
    Cleared,
    /// Folders, git's objects and ordinary files.
    Content,
    /// The rest of a git folder.
    Git,
    /// Refs.
    Refs,
    /// HEAD and the index.
    Heads,
    /// Gone.
    Gone,
}

impl Order {
    /// When to send a path that is there.
    #[must_use]
    pub fn present(path: &FilePath, folder: bool) -> Self {
        let mut parts = path.parts().skip_while(|part| *part != b".git").skip(1);
        let (Some(first), false) = (parts.next(), folder) else {
            return Self::Content;
        };
        match first {
            b"HEAD" | b"index" => Self::Heads,
            b"refs" | b"packed-refs" => Self::Refs,
            b"objects" if !path.name().ends_with(b".idx") => Self::Content,
            // A linked worktree's own HEAD and index, a submodule's refs.
            b"worktrees" | b"modules" if matches!(path.name(), b"HEAD" | b"index") => Self::Heads,
            _ => Self::Git,
        }
    }
}
