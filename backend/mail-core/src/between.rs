//! The mail between a person and one address, for the card a name opens.

use alloc::{vec, vec::Vec};

use serde_json::{json, Value};

use crate::{Address, Folders, Page, Refused, Summary};

/// How many messages are asked for, and how many are shown.
#[derive(Clone, Copy)]
enum Most {
    /// The server matches words of an address, so some are not its mail.
    Asked,
    Shown,
}

impl Most {
    fn count(self) -> usize {
        match self {
            Most::Asked => 25,
            Most::Shown => 5,
        }
    }
}

/// One address, and the requests about the mail with it.
#[derive(Debug, Clone, Copy)]
pub struct Between<'a> {
    address: &'a str,
}

impl<'a> Between<'a> {
    /// # Errors
    /// When `address` is not a mail address.
    pub fn with(address: &'a str) -> Result<Between<'a>, Refused> {
        if Address::valid(address) {
            Ok(Between { address })
        } else {
            Err(Refused::new(400, "that is not a mail address"))
        }
    }

    /// The folders that say nothing about an acquaintance: what was thrown
    /// away, held back or never sent.
    fn left_out(folders: &Folders) -> Vec<&str> {
        ["trash", "junk", "drafts"]
            .into_iter()
            .filter_map(|role| folders.with_role(role))
            .chain(folders.quarantine())
            .collect()
    }

    pub(crate) fn calls(&self, account: &str, folders: &Folders) -> Vec<Value> {
        vec![
            json!(["Email/query", {
                "accountId": account,
                "filter": { "operator": "AND", "conditions": [
                    { "inMailboxOtherThan": Self::left_out(folders) },
                    { "operator": "OR", "conditions": [
                        { "from": self.address },
                        { "to": self.address },
                    ] },
                ] },
                "sort": [{ "property": "receivedAt", "isAscending": false }],
                "limit": Most::Asked.count(),
            }, "q"]),
            Page::found_call(account),
        ]
    }

    /// The newest of the messages found that are with that very address.
    pub(crate) fn read(&self, resp: &Value) -> Result<Vec<Summary>, Refused> {
        let mut messages = Page::read(resp, 0)?.into_messages();
        messages.retain(|message| self.is_with(message));
        messages.truncate(Most::Shown.count());
        Ok(messages)
    }

    fn is_with(&self, message: &Summary) -> bool {
        let mut everyone = message.from().iter().chain(message.to());
        everyone.any(|who| who.email().eq_ignore_ascii_case(self.address))
    }
}
