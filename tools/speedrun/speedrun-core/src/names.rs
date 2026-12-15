//! Closed sets of names as enums, in place of string-list constants.

/// A closed set of names: each variant spells one.
pub trait NameSet: Copy + Sized + 'static {
    /// Every variant, in order.
    fn all() -> &'static [Self];
    /// The text this variant stands for.
    fn name(self) -> &'static str;
    /// Whether `text` is one of the names.
    #[must_use]
    fn contains(text: &str) -> bool {
        Self::all().iter().any(|v| v.name() == text)
    }
}
