//! The page at `/stats`: a fixed document with this proxy's values in it.

use alloc::string::String;

/// The stats page.
pub struct StatsPage;

impl StatsPage {
    /// The page for `repository`, opening on the totals in `json`.
    #[must_use]
    pub fn render(repository: &str, json: &str) -> String {
        include_str!("stats.html")
            .replace("{{repository}}", &Self::escape(repository))
            .replace("{{totals}}", json)
    }

    fn escape(value: &str) -> String {
        value
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }
}
