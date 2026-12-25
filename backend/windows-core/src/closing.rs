//! The shares taken away whose open connections still have to be closed,
//! and what Samba's files keep of the people who may still use theirs.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::string::String;

use crate::{Account, Ready};

/// Shares to close, by name. One that could not be closed stays for the
/// next try.
#[derive(Debug, Default)]
pub struct Closing(BTreeSet<String>);

impl Closing {
    /// The lines of a `smbpasswd` that still hold for `ready`; the shares
    /// of the others are to be closed.
    pub fn passwords(&mut self, text: &str, ready: &[Ready<'_>]) -> String {
        let mut rest = String::with_capacity(text.len());
        for line in text.lines() {
            let mut fields = line.split(':');
            let name = Account::name_of(fields.next().unwrap_or_default());
            let hash = fields.nth(2);
            let holds = ready
                .iter()
                .any(|person| person.account.name == name && hash == Some(person.nt));
            if holds {
                Self::keep(&mut rest, line);
            } else {
                self.0.insert(Account::share_name(name));
            }
        }
        rest
    }

    /// A `shares.conf` without the shares of people not in `ready`, which
    /// are to be closed.
    pub fn shares(&mut self, text: &str, ready: &[Ready<'_>]) -> String {
        let mut rest = String::with_capacity(text.len());
        let mut keeping = true;
        for line in text.lines() {
            let header = line
                .strip_prefix('[')
                .and_then(|name| name.strip_suffix(']'));
            if let Some(share) = header {
                keeping = share == "global"
                    || ready
                        .iter()
                        .any(|person| Account::share_name(&person.account.name) == share);
                if !keeping {
                    self.0.insert(share.to_owned());
                }
            }
            if keeping {
                Self::keep(&mut rest, line);
            }
        }
        rest
    }

    /// Ask `close` for each share, and forget those it closed.
    pub fn close(&mut self, mut close: impl FnMut(&str) -> bool) {
        self.0.retain(|share| !close(share));
    }

    #[must_use]
    pub fn is_done(&self) -> bool {
        self.0.is_empty()
    }

    /// Every connection was closed at once.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    fn keep(rest: &mut String, line: &str) {
        rest.push_str(line);
        rest.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::vec;

    use super::*;
    use crate::{Groups, Learned};

    #[test]
    fn a_new_password_and_a_lost_share_are_both_closed() {
        let account = |name: &str| Account {
            name: name.to_string(),
            display_name: String::new(),
            groups: vec![],
            disabled: false,
            hash: "$argon".to_string(),
        };
        let everyone = [account("eva")];
        let password = String::from_utf8(vec![b'o', b'n', b'e']).unwrap();
        let mut learned = Learned::default();
        learned.learn(&everyone[0], &password);
        let groups = Groups {
            owner: "owner",
            marks: &[],
        };
        let ready = Ready::among(&everyone, &learned, groups);
        let holds = alloc::format!("losos-win-eva:1:X:{}:[U]:\n", ready[0].nt);

        let mut closing = Closing::default();
        assert_eq!(closing.passwords(&holds, &ready), holds);
        assert!(closing.is_done());
        assert_eq!(
            closing.passwords("losos-win-eva:1:X:OLD:[U]:\n", &ready),
            ""
        );
        let shares = "[eva]\npath = a\n[oma]\npath = b\n[global]\n";
        assert_eq!(
            closing.shares(shares, &ready),
            "[eva]\npath = a\n[global]\n"
        );

        let mut asked = vec![];
        closing.close(|share| {
            asked.push(share.to_string());
            share == "eva"
        });
        assert_eq!(asked, ["eva", "oma"]);
        assert!(!closing.is_done());
    }
}
