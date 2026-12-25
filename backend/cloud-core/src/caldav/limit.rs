//! How long a calendar or contacts body may be.

/// The most bytes a request's body has.
#[derive(Debug, Clone, Copy)]
pub enum BodyLimit {
    /// A PROPFIND, REPORT or PROPPATCH.
    Xml = 1 << 20,
    /// One calendar object or card.
    Object = 10 << 20,
}

impl BodyLimit {
    #[must_use]
    pub const fn bytes(self) -> usize {
        self as usize
    }
}
