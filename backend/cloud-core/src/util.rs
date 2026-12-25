//! Small helpers the cloud's modules share: names in addresses, dates in
//! headers, bytes as hex and tokens out of random bytes.

mod href;
mod stamp;
mod token;

pub use href::Href;
pub use stamp::Stamp;
pub use token::{Hex, Token};
