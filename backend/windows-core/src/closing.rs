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
                .any(|person| *person.account().name() == name && hash == Some(person.nt()));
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
                        .any(|person| Account::share_name(person.account().name()) == share);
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
mod tests;
