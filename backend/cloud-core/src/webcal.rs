//! A subscribed calendar's feed: the addresses it may have, how curl is
//! asked for it, what curl's output says, and the words the fetcher and
//! the cloud exchange.

mod curl;
mod feed;
mod wire;

pub use curl::Curl;
pub use feed::{Feed, Limit};
pub use wire::{Answer, Request};
