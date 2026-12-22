//! The mail between a person and one address, for the card a name opens.

use serde_json::{json, Value};

use super::SUMMARY_PROPS;
use super::{parse_list, quarantine_of, valid_address, with_role, Mail, Mailbox, Refused, Summary};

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
struct Between<'a> {
    address: &'a str,
}

impl Between<'_> {
    /// The folders that say nothing about an acquaintance: what was thrown
    /// away, held back or never sent.
    fn left_out(boxes: &[Mailbox]) -> Vec<&str> {
        ["trash", "junk", "drafts"]
            .into_iter()
            .filter_map(|role| with_role(boxes, role))
            .chain(quarantine_of(boxes))
            .collect()
    }

    fn calls(&self, account: &str, boxes: &[Mailbox]) -> Vec<Value> {
        vec![
            json!(["Email/query", {
                "accountId": account,
                "filter": { "operator": "AND", "conditions": [
                    { "inMailboxOtherThan": Self::left_out(boxes) },
                    { "operator": "OR", "conditions": [
                        { "from": self.address },
                        { "to": self.address },
                    ] },
                ] },
                "sort": [{ "property": "receivedAt", "isAscending": false }],
                "limit": Most::Asked.count(),
            }, "q"]),
            json!(["Email/get", {
                "accountId": account,
                "#ids": { "resultOf": "q", "name": "Email/query", "path": "/ids" },
                "properties": SUMMARY_PROPS,
            }, "g"]),
        ]
    }

    fn is_with(&self, message: &Summary) -> bool {
        let mut everyone = message.from.iter().chain(&message.to);
        everyone.any(|who| who.email.eq_ignore_ascii_case(self.address))
    }
}

impl Mail {
    /// The newest mail in `person`'s own mailbox from or to `address`.
    pub(crate) fn between(
        &self,
        person: &crate::people::Person,
        address: &str,
    ) -> Result<Vec<Summary>, Refused> {
        if !valid_address(address) {
            return Err(Refused {
                status: 400,
                message: "that is not a mail address".into(),
            });
        }
        let between = Between { address };
        let boxes = self.all_mailboxes(person)?;
        let (_, resp) = self.jmap(person, |account| between.calls(account, &boxes))?;
        let mut messages = parse_list(&resp, 0)?.messages;
        messages.retain(|message| between.is_with(message));
        messages.truncate(Most::Shown.count());
        Ok(messages)
    }
}
