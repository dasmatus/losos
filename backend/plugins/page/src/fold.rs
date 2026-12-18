//! A titled section of a settings page as a fold: the script page's
//! accordion (`screens/settings/folds.tsx`) as a `<details>`, its title
//! the `<summary>` and the section's groups after it. The first fold of a
//! page is drawn open, the rest folded.

use crate::html::{el, El};
use crate::ui::icon;

/// The two ways a page draws a fold.
pub struct Fold;

impl Fold {
    /// The first section of a page: open.
    #[must_use]
    pub fn open(title: &str) -> El {
        Self::drawn(title).attr("open", "")
    }

    /// Any later section: folded until the person opens it.
    #[must_use]
    pub fn folded(title: &str) -> El {
        Self::drawn(title)
    }

    fn drawn(title: &str) -> El {
        let summary = el("summary")
            .class("list-none [&::-webkit-details-marker]:hidden")
            .class("flex cursor-pointer items-center justify-between gap-4 rounded-control px-1.5 py-1 text-muted transition-colors duration-150 hover:bg-sunk/60 hover:text-ink")
            .child(el("h2").class("text-[12.5px] leading-snug font-medium").text(title))
            .child(icon(
                crate::icons::ARROW_DOWN_01,
                14,
                "shrink-0 text-faint transition-transform duration-200 group-open/fold:rotate-180",
            ));
        el("details")
            .attr("data-fold", title)
            .class("group/fold mb-4 flex flex-col gap-1.5 last:mb-0")
            .child(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::Fold;

    fn tag(html: &str) -> &str {
        &html[..html.find('>').unwrap_or(html.len())]
    }

    #[test]
    fn the_first_fold_is_open_and_a_later_one_folded() {
        let open = Fold::open("Name").render().into_string();
        let folded = Fold::folded("Reaching it").render().into_string();
        assert!(tag(&open).starts_with("<details") && tag(&open).contains(" open"));
        assert!(!tag(&folded).contains(" open"), "{folded}");
        assert!(open.contains("data-fold=\"Name\"") && open.contains("<summary"));
        assert!(
            open.contains(">Name</h2>"),
            "the title heads the summary: {open}"
        );
    }
}
