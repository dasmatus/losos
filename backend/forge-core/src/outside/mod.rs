//! What LosOS Repos reads from other sites: the pictures people put in
//! descriptions and comments. Which pictures those are, how curl is asked
//! for one, and the words the server and the fetcher exchange.

mod curl;
mod linked;
mod wire;

pub use curl::Curl;
pub use linked::{GithubFile, Linked};
pub use wire::{Answer, Ask, Limit};
