//! The five categories a workflow state falls into.

use serde::Serialize;

/// Where a state sits in the flow of work. Linear's five.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Backlog,
    Unstarted,
    Started,
    Done,
    Canceled,
}

impl Category {
    /// All five, in the order work flows.
    #[must_use]
    pub fn all() -> [Category; 5] {
        [
            Category::Backlog,
            Category::Unstarted,
            Category::Started,
            Category::Done,
            Category::Canceled,
        ]
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Category::Backlog => "backlog",
            Category::Unstarted => "unstarted",
            Category::Started => "started",
            Category::Done => "done",
            Category::Canceled => "canceled",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Category> {
        Category::all().into_iter().find(|c| c.as_str() == name)
    }

    /// Done or canceled: the issue is over, and counts as closed for its
    /// repository.
    #[must_use]
    pub fn closed(self) -> bool {
        matches!(self, Category::Done | Category::Canceled)
    }

    /// Nobody has started on it: a pull request that names it moves it on.
    #[must_use]
    pub fn waits(self) -> bool {
        matches!(self, Category::Backlog | Category::Unstarted)
    }

    /// What a move from this category to `after` says: closed, reopened or
    /// nothing.
    #[must_use]
    pub fn closing(self, after: Category) -> Option<&'static str> {
        match (self.closed(), after.closed()) {
            (false, true) => Some("closed"),
            (true, false) => Some("reopened"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Category;

    #[test]
    fn a_move_closes_reopens_or_says_nothing() {
        let (started, done) = (Category::Started, Category::Done);
        assert_eq!(started.closing(done), Some("closed"));
        assert_eq!(done.closing(started), Some("reopened"));
        assert_eq!(done.closing(Category::Canceled), None);
        assert_eq!(Category::Backlog.closing(started), None);
    }
}
