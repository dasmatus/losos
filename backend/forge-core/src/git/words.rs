//! One command line of git.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// The arguments of one git command, in order.
pub(super) struct Words;

impl Words {
    pub(super) fn of(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }
}
