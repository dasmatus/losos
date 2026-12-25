//! Who a picture came from, as a chat ID or a mail address.

use alloc::string::{String, ToString};

use super::Limit;

/// Reads the ID of a sender.
#[derive(Debug, Clone, Copy)]
pub struct Sender;

impl Sender {
    /// A chat ID (`@name:server`) or a mail address, folded to lower case,
    /// or `None` for anything else.
    #[must_use]
    pub fn valid(id: &str) -> Option<String> {
        let id = id.trim();
        if id.is_empty()
            || id.len() > Limit::Address.size()
            || id
                .chars()
                .any(|letter| letter.is_control() || letter.is_whitespace())
        {
            return None;
        }
        let shaped = if let Some(rest) = id.strip_prefix('@') {
            rest.split_once(':')
                .is_some_and(|(local, server)| !local.is_empty() && !server.is_empty())
        } else {
            id.split_once('@').is_some_and(|(local, domain)| {
                !local.is_empty() && domain.contains('.') && !domain.contains('@')
            })
        };
        shaped.then(|| Sender::fold(id))
    }

    /// The same, or the sentence saying what an ID looks like.
    /// # Errors
    /// When `id` is neither a chat ID nor a mail address.
    pub fn checked(id: &str) -> Result<String, String> {
        Sender::valid(id)
            .ok_or_else(|| "id is a chat ID such as @ana:box.local or a mail address".to_string())
    }

    pub(super) fn fold(id: &str) -> String {
        id.trim().to_lowercase()
    }
}
