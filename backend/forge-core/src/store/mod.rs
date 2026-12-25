//! The speedrun store beside each `.git`: its name, which way the two are
//! brought in step, and what is asked of `speedrun`.

mod direction;
mod sides;

pub use direction::Direction;
pub use sides::Sides;

use alloc::format;
use alloc::string::{String, ToString};

/// Names and lines of a repository's speedrun store.
pub struct Mirror;

impl Mirror {
    /// `notes.git` → `notes.speedrun`: the store's name beside the
    /// repository's.
    #[must_use]
    pub fn beside(git_dir: &str) -> String {
        let base = git_dir.strip_suffix(".git").unwrap_or(git_dir);
        format!("{base}.speedrun")
    }

    /// `PATH` for speedrun: the folder of the server's git, if its address
    /// has one, before the server's own.
    #[must_use]
    pub fn tool_path(git_folder: Option<&str>, own: &str) -> String {
        match git_folder.filter(|folder| !folder.is_empty()) {
            Some(folder) => format!("{folder}:{own}"),
            None => own.to_string(),
        }
    }

    /// What a failed copy is reported as.
    #[must_use]
    pub fn failure(direction: Direction, git_dir: &str, stderr: &str) -> String {
        format!(
            "speedrun mirror {} {git_dir} failed: {}",
            direction.verb(),
            stderr.trim()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, Mirror};

    #[test]
    fn a_store_is_named_after_its_repository() {
        assert_eq!(Mirror::beside("notes.git"), "notes.speedrun");
        assert_eq!(Mirror::beside("notes.wiki.git"), "notes.wiki.speedrun");
        assert_eq!(Mirror::beside(""), ".speedrun");
    }

    #[test]
    fn the_servers_git_comes_first() {
        assert_eq!(Mirror::tool_path(Some("/git/bin"), "/bin"), "/git/bin:/bin");
        assert_eq!(Mirror::tool_path(Some(""), "/bin"), "/bin");
        assert_eq!(Mirror::tool_path(None, "/bin"), "/bin");
    }

    #[test]
    fn a_failure_names_the_way_and_the_repository() {
        assert_eq!(
            Mirror::failure(Direction::Export, "/r/a.git", "no store\n"),
            "speedrun mirror export /r/a.git failed: no store"
        );
    }
}
