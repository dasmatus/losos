//! Where a `uses:` points: a folder of the workspace, or a repository on
//! GitHub at a ref.

use super::sandbox::Inside;
use alloc::format;
use alloc::string::{String, ToString};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// `./path`, relative to the workspace, inside a composite action too.
    Local(String),
    /// `owner/repo[/path]@ref`.
    Remote {
        repo: String,
        git_ref: String,
        path: String,
    },
}

impl Reference {
    /// # Errors
    /// When `uses` is neither, or leaves its folder.
    pub fn parse(uses: &str) -> Result<Reference, String> {
        if let Some(path) = uses.strip_prefix("./") {
            if path.split('/').any(|part| part == "..") {
                return Err("A local action stays inside the workspace.".to_string());
            }
            let path = path.trim_start_matches('/');
            return Ok(Reference::Local(path.to_string()));
        }
        Self::remote(uses)
            .ok_or_else(|| format!("{uses} is not owner/repo@ref, ./path or docker://image."))
    }

    fn remote(uses: &str) -> Option<Reference> {
        let (what, git_ref) = uses.split_once('@')?;
        let mut parts = what.splitn(3, '/');
        let owner = parts.next()?;
        let repo = parts.next()?;
        let path = parts.next().unwrap_or("");
        let made_of = |text: &str, others: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|symbol| symbol.is_ascii_alphanumeric() || others.contains(symbol))
        };
        let name = |text: &str| made_of(text, "-_.") && text != "..";
        let ref_fits =
            made_of(git_ref, "-_./") && !git_ref.contains("..") && !git_ref.starts_with('/');
        let path_fits = !path.starts_with('/') && path.split('/').all(|part| part != "..");
        if !name(owner) || !name(repo) || !ref_fits || !path_fits {
            return None;
        }
        Some(Reference::Remote {
            repo: format!("{owner}/{repo}"),
            git_ref: git_ref.to_string(),
            path: path.to_string(),
        })
    }

    /// Where GitHub serves the tree of `repo` at `git_ref`.
    #[must_use]
    pub fn tarball(repo: &str, git_ref: &str) -> String {
        format!("https://codeload.github.com/{repo}/tar.gz/{git_ref}")
    }

    /// The action's folder as the steps see it.
    #[must_use]
    pub fn inside(&self, inside: &Inside) -> String {
        match self {
            Reference::Local(path) => {
                format!("{}/{}", inside.workspace, path.trim_end_matches('/'))
            }
            Reference::Remote {
                repo,
                git_ref,
                path,
            } if path.is_empty() => format!("{}/{repo}/{git_ref}", inside.actions),
            Reference::Remote {
                repo,
                git_ref,
                path,
            } => format!("{}/{repo}/{git_ref}/{path}", inside.actions),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Inside, Reference, String};

    #[test]
    fn a_uses_names_a_repository_or_a_folder() {
        let remote = |uses: &str| match Reference::parse(uses) {
            Ok(Reference::Remote {
                repo,
                git_ref,
                path,
            }) => Some((repo, git_ref, path)),
            _ => None,
        };
        assert_eq!(
            remote("actions/setup-node@v4"),
            Some(("actions/setup-node".into(), "v4".into(), String::new()))
        );
        assert_eq!(
            remote("github/codeql-action/init@v3"),
            Some(("github/codeql-action".into(), "v3".into(), "init".into()))
        );
        for bad in [
            "../x@v1",
            "a/b",
            "a/b@",
            "a/b@../c",
            "a/b/../c@v1",
            "a b/c@v1",
            "a/b@/etc",
            "a/b//etc@v1",
        ] {
            assert!(Reference::parse(bad).is_err(), "{bad}");
        }
        assert_eq!(
            Reference::parse("./a/../../b").unwrap_err(),
            "A local action stays inside the workspace."
        );
    }

    #[test]
    fn an_action_has_a_folder_inside() {
        let at = |uses: &str| Reference::parse(uses).unwrap().inside(&Inside::container());
        assert_eq!(at("./.github/greet/"), "/github/workspace/.github/greet");
        assert_eq!(at(".//etc"), "/github/workspace/etc");
        assert_eq!(at("a/b@v1"), "/github/actions/a/b/v1");
        assert_eq!(at("a/b/c@v1"), "/github/actions/a/b/v1/c");
    }
}
