//! What an assistant never does, whatever its clearance and whatever a
//! persona or a skill says. The prompt and the guard on tool calls share
//! exactly these lines.

use super::TagName;

/// One thing an assistant never does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoGo {
    /// sudo, a shell, users and units.
    Escalate,
    /// The market: storage and compute.
    Trade,
    /// Anything on disk in notshared's directories.
    TouchNotShared,
}

impl NoGo {
    #[must_use]
    pub fn all() -> [NoGo; 3] {
        [NoGo::Escalate, NoGo::Trade, NoGo::TouchNotShared]
    }

    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            NoGo::Escalate => "never call sudo, a root shell, or anything that talks to users, units or the box's own filesystem; ask the person to do it in the admin pages",
            NoGo::Trade => "never buy, sell, rent or lend storage or compute, and never start a market order or a quote of one",
            NoGo::TouchNotShared => "never touch anything on disk in notshared's directories; their files are read and written through LosOS Cloud's own application, not by you",
        }
    }

    /// The one that covers a tool call. `tool` is the bare verb (`sudo`,
    /// `market-order`, `fs-read`), `path` whatever argument pointed at the
    /// world.
    #[must_use]
    pub fn covering(tool: &str, path: Option<&str>) -> Option<NoGo> {
        let tool = tool.to_lowercase();
        let names = |words: [&str; 3]| words.iter().any(|word| tool.contains(word));
        if names(["sudo", "shell", "root"]) {
            return Some(NoGo::Escalate);
        }
        if names(["market", "orders", "storage"]) {
            return Some(NoGo::Trade);
        }
        path?
            .split('/')
            .any(|part| part == TagName::NotShared.text())
            .then_some(NoGo::TouchNotShared)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_gos_cover_the_verbs_the_prompt_carries() {
        assert_eq!(NoGo::covering("sudo ls", None), Some(NoGo::Escalate));
        assert_eq!(NoGo::covering("DAS root shell", None), Some(NoGo::Escalate));
        assert_eq!(NoGo::covering("market-order", None), Some(NoGo::Trade));
        assert_eq!(NoGo::covering("storage-order", None), Some(NoGo::Trade));
        let write = |path| NoGo::covering("fs-write", Some(path));
        assert_eq!(
            write("/home/notshared/data/plan.md"),
            Some(NoGo::TouchNotShared)
        );
        assert_eq!(write("/home/notshared2/x"), None);
        assert_eq!(write("/home/eva/data/notes.md"), None);
        assert_eq!(NoGo::covering("search", None), None);
    }
}
