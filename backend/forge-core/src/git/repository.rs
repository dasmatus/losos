//! Making a bare repository and setting it up.

use super::words::Words;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The command lines a repository is made and set up with.
pub struct Repository;

impl Repository {
    /// The option that points git at the repository in `dir`.
    #[must_use]
    pub fn option(dir: &str) -> String {
        format!("--git-dir={dir}")
    }

    /// A new, empty bare repository whose `HEAD` names `branch`; its path
    /// comes after.
    #[must_use]
    pub fn init_args(branch: &str) -> Vec<String> {
        let first = format!("--initial-branch={branch}");
        Words::of(&["init", "--bare", "--quiet", &first])
    }

    /// Every repository's setup: partial clones, branch rewrites (protected
    /// ones are checked first), and no pushed tree with a name a checkout
    /// would leave the folder by (`..`, `/`).
    #[must_use]
    pub fn settings() -> [(&'static str, &'static str); 6] {
        [
            ("receive.fsckObjects", "true"),
            ("uploadpack.allowFilter", "true"),
            ("uploadpack.allowAnySHA1InWant", "true"),
            ("receive.denyNonFastForwards", "false"),
            ("receive.advertisePushOptions", "true"),
            ("core.logAllRefUpdates", "false"),
        ]
    }

    /// `git mktree`'s input for a tree holding `blob` as its `README.md`.
    #[must_use]
    pub fn readme_tree(blob: &str) -> String {
        format!("100644 blob {blob}\tREADME.md\n")
    }

    /// A setting or a name git printed, or `None` for an empty line.
    #[must_use]
    pub fn answer(out: &str) -> Option<String> {
        Some(out.trim().to_string()).filter(|text| !text.is_empty())
    }

    /// What a failed git command is reported as.
    #[must_use]
    pub fn failure(command: &str, stderr: &str) -> String {
        format!("git {command} failed: {}", stderr.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::Repository;

    #[test]
    fn an_empty_answer_is_none() {
        assert_eq!(Repository::answer("main\n").as_deref(), Some("main"));
        assert_eq!(Repository::answer(" \n"), None);
    }

    #[test]
    fn a_failure_names_the_command_and_says_why() {
        assert_eq!(
            Repository::failure("log", "fatal: bad object\n"),
            "git log failed: fatal: bad object"
        );
    }
}
