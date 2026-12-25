//! What a widget's id looks like.

/// What a widget's id looks like.
pub struct WidgetId;

impl WidgetId {
    /// Ids are `w` and digits, minted here, never by the page.
    #[must_use]
    pub fn is_widget_id(id: &str) -> bool {
        id.len() > 1
            && id.len() <= 24
            && id.starts_with('w')
            && id[1..].bytes().all(|b| b.is_ascii_digit())
    }
}
