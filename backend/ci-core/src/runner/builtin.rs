//! The actions that stand for GitHub's own services and LosOS's.

use crate::expr::Loose;
use alloc::string::String;
use serde_json::{Map, Value};

/// An action the runner answers itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Checkout,
    Cache,
    UploadArtifact,
    DownloadArtifact,
    PmRecipe,
    NixBuild,
}

impl Builtin {
    /// The one `uses` names, whatever ref it asks for.
    #[must_use]
    pub fn of(uses: &str) -> Option<Builtin> {
        let name = uses.split('@').next().unwrap_or("").to_ascii_lowercase();
        match name.as_str() {
            "actions/checkout" => Some(Builtin::Checkout),
            "actions/cache" | "actions/cache/restore" | "actions/cache/save" => {
                Some(Builtin::Cache)
            }
            "actions/upload-artifact" => Some(Builtin::UploadArtifact),
            "actions/download-artifact" => Some(Builtin::DownloadArtifact),
            "losos-project/pm" => Some(Builtin::PmRecipe),
            "losos/nix-build" => Some(Builtin::NixBuild),
            _ => None,
        }
    }

    /// What the log says about a checkout: the files are there already.
    #[must_use]
    pub fn checkout(with: &Map<String, Value>) -> &'static str {
        let elsewhere = with
            .get("repository")
            .is_some_and(|repository| !Loose::to_text(repository).is_empty());
        if elsewhere {
            "##[warning]actions/checkout of another repository is not supported here; the job's own commit is in the workspace."
        } else {
            "The commit's files are already in the workspace."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Builtin, Map};
    use serde_json::json;

    #[test]
    fn github_s_services_are_answered_here() {
        assert_eq!(Builtin::of("Actions/Checkout@v4"), Some(Builtin::Checkout));
        assert_eq!(Builtin::of("actions/cache/save@v4"), Some(Builtin::Cache));
        assert_eq!(Builtin::of("actions/setup-node@v4"), None);
        assert!(!Builtin::checkout(&Map::new()).starts_with("##"));
        let with = [("repository".into(), json!("a/b"))].into_iter().collect();
        assert!(Builtin::checkout(&with).starts_with("##[warning]"));
    }
}
