//! A column, and where its cards are in the flow of work.

use crate::tracker::records::WorkflowState;
use crate::tracker::Category;
use alloc::string::String;

/// A column as the cloud kept it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(id, title), build)]
pub struct Column {
    id: i64,
    title: String,
    /// `open` or `closed`, when the board moved issues with its cards.
    state: Option<String>,
}

impl Column {
    /// Where the column's cards are in the flow of work, by what it is
    /// called and whether the board said it closes issues; `first` for the
    /// board's first column.
    #[must_use]
    pub fn category(&self, first: bool) -> Category {
        Self::category_of(&self.title, self.state.as_deref() == Some("closed"), first)
    }

    fn category_of(title: &str, closed: bool, first: bool) -> Category {
        let title = title.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| title.contains(w));
        if closed
            || has(&[
                "done", "closed", "finished", "complete", "hotovo", "erledigt", "fertig",
            ])
        {
            Category::Done
        } else if has(&["cancel", "won't", "wontfix", "zrušen", "abgebrochen"]) {
            Category::Canceled
        } else if has(&["backlog", "someday", "ideas", "nápady", "ideen"]) {
            Category::Backlog
        } else if has(&[
            "doing",
            "progress",
            "review",
            "testing",
            "rozpracované",
            "in arbeit",
        ]) {
            Category::Started
        } else if first || has(&["to do", "todo", "to-do", "next", "open", "urobiť", "zu tun"]) {
            Category::Unstarted
        } else {
            Category::Started
        }
    }

    /// The state of a workflow the column's cards go to: the one of its
    /// name, else the first of its category, else the first of all.
    #[must_use]
    pub fn state_in<'a>(
        &self,
        flow: &'a [WorkflowState],
        first: bool,
    ) -> Option<&'a WorkflowState> {
        let category = self.category(first);
        flow.iter()
            .find(|s| s.name().eq_ignore_ascii_case(self.title.trim()))
            .or_else(|| WorkflowState::first(flow, category))
            .or_else(|| flow.first())
    }
}

#[cfg(test)]
mod tests;
