//! Signed identity facts from a person's home box: who someone is, which
//! groups they hold there and when the statement expires, with no password,
//! hash or token. A receiving box writes a local account only after it has
//! checked the issuer's key, the subject's server, the expiry and the
//! sequence against what it already knows.

mod assertion;
mod claims;
mod refusal;
mod word;

pub use assertion::{Assertion, Checked, Existing, IssuerKeys};
pub use claims::Claims;
pub use refusal::Refusal;
pub use word::Word;
