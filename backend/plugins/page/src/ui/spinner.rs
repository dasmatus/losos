//! The turning mark of a running job.

use super::icon;
use crate::html::el;
use crate::html::Html;

// ── Motion while something runs ─────────────────────────────────────────

/// The turning mark of a running job.
pub struct Spinner;

impl Spinner {
    /// components/ui/spinner.tsx.
    #[must_use]
    pub fn spinner(size: u32, label: &str, class: &str) -> Html {
        el("span")
            .attr("role", "status")
            .attr("data-slot", "spinner")
            .class("inline-flex items-center")
            .class(class)
            .child(icon(crate::icons::LOADING_03, size, "animate-spin-slow"))
            .child(el("span").class("sr-only").text(label))
            .into()
    }
}
