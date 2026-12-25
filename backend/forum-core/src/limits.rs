//! How much the Forum takes in one piece, and the categories it makes.

use alloc::{format, string::String};

/// A category the box makes itself, found by its slug.
#[derive(Clone, Copy)]
pub enum Builtin {
    /// Where the blogs' comments live (the API's `comment`).
    BlogComments,
}

impl Builtin {
    #[must_use]
    pub fn slug(self) -> &'static str {
        match self {
            Builtin::BlogComments => "blog-comments",
        }
    }
}

/// How much the store takes in one piece.
#[derive(Clone, Copy)]
pub enum Limit {
    /// A title, in characters.
    Title,
    /// A post, in bytes. A post is a message, not a document.
    Body,
    /// A blog article, in bytes.
    Article,
    /// Rows on one page of a list.
    Page,
}

impl Limit {
    #[must_use]
    pub fn size(self) -> usize {
        match self {
            Limit::Title => 200,
            Limit::Body => 64 * 1024,
            Limit::Article => 512 * 1024,
            Limit::Page => 30,
        }
    }

    /// Whether a page with this many `rows` is full, so that another may
    /// follow it.
    #[must_use]
    pub fn fills_page(rows: usize) -> bool {
        rows == Limit::Page.size()
    }

    /// The query that opens the last page of a list of `count` rows: nothing
    /// while they fit on the first one.
    #[must_use]
    pub fn last_page_query(count: i64) -> String {
        let last = usize::try_from(count).unwrap_or(1).saturating_sub(1) / Limit::Page.size();
        if last == 0 {
            String::new()
        } else {
            format!("?page={last}")
        }
    }
}

#[test]
fn the_last_page_holds_the_newest_row() {
    for (count, query) in [(-1, ""), (0, ""), (1, ""), (30, ""), (31, "?page=1")] {
        assert_eq!(Limit::last_page_query(count), query, "{count}");
    }
    assert_eq!(Limit::last_page_query(61), "?page=2");
}

#[test]
fn only_a_full_page_has_one_after_it() {
    assert!(!Limit::fills_page(0));
    assert!(!Limit::fills_page(29));
    assert!(Limit::fills_page(30));
}
