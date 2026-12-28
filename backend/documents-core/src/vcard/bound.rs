//! How much of each thing a contact keeps, so a hostile file cannot grow
//! one without end.

/// The most of each thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Bound {
    /// Characters in a field.
    Field = 500,
    /// Characters in a note.
    Note = 4000,
    /// Emails, phones, addresses, links or tags, each.
    List = 16,
    /// Characters in a tag.
    Tag = 64,
    /// Bytes of a photo before base64; it is scaled down afterwards.
    PhotoIn = 4 * 1024 * 1024,
}

impl Bound {
    #[must_use]
    pub fn size(self) -> usize {
        self as usize
    }
}
