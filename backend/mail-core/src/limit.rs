//! How much one person, message or answer may be.

/// The sizes and counts LosOS Mail keeps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// Files one message may carry.
    Attachments,
    /// Their bytes together. The send route's body limit follows from it.
    AttachmentBytes,
    /// The largest body `POST /api/mail/send` takes: the files in base64,
    /// the text and room for the rest.
    SendBytes,
    /// Messages per page of a mailbox.
    Page,
    /// Recipients one message may have.
    Recipients,
    /// The longest subject: the line limit of RFC 5322, less the header name.
    Subject,
    /// The largest body a person may write.
    Body,
    /// The largest `OpenPGP` body: an encrypted 1 MiB message, armoured,
    /// with room to spare.
    Armored,
    /// The largest request body the mail routes take.
    Request,
    /// The largest answer read from the server: a message with its bodies,
    /// or an attachment.
    Answer,
    /// The largest key the box takes or fetches. A key with a photo and
    /// many signatures is a few hundred kilobytes.
    Key,
    /// Keys learned from Autocrypt one person keeps.
    Peers,
}

impl Limit {
    /// The number itself, in bytes or in things.
    #[must_use]
    pub fn value(self) -> usize {
        let mib = 1024 * 1024;
        match self {
            Limit::Attachments => 20,
            Limit::AttachmentBytes => 20 * mib,
            Limit::SendBytes => {
                Limit::AttachmentBytes.value() / 3 * 4 + Limit::Body.value() + 64 * 1024
            }
            Limit::Page | Limit::Recipients => 50,
            Limit::Subject => 900,
            Limit::Body => mib,
            Limit::Armored => 3 * mib,
            Limit::Request => Limit::Armored.value() + 64 * 1024,
            Limit::Answer => 64 * mib,
            Limit::Key => 512 * 1024,
            Limit::Peers => 2000,
        }
    }
}
