//! What a person may do in a collection, and which reports it answers.

use super::Kind;
use alloc::string::String;
use core::fmt::Write;

/// What the signed-in person may do in a collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rights {
    /// Their own.
    Owner,
    /// A subscribed calendar is read and renamed, never written: its
    /// events come from the feed.
    Reader,
}

impl Rights {
    #[must_use]
    pub fn of(read_only: bool) -> Rights {
        if read_only {
            Rights::Reader
        } else {
            Rights::Owner
        }
    }

    /// `<d:current-user-privilege-set>`'s inside.
    #[must_use]
    pub fn privileges(self) -> String {
        let all: &[&str] = match self {
            Rights::Reader => &[
                "<d:read/>",
                "<d:write-properties/>",
                "<d:read-current-user-privilege-set/>",
                "<cal:read-free-busy/>",
            ],
            Rights::Owner => &[
                "<d:all/>",
                "<d:read/>",
                "<d:write/>",
                "<d:write-properties/>",
                "<d:write-content/>",
                "<d:bind/>",
                "<d:unbind/>",
                "<d:read-current-user-privilege-set/>",
                "<cal:read-free-busy/>",
            ],
        };
        all.iter().fold(String::new(), |mut out, privilege| {
            let _ = write!(out, "<d:privilege>{privilege}</d:privilege>");
            out
        })
    }

    /// `<d:supported-report-set>`'s inside.
    #[must_use]
    pub fn reports(kind: Kind) -> String {
        let list: &[&str] = match kind {
            Kind::Calendar => &[
                "<cal:calendar-multiget/>",
                "<cal:calendar-query/>",
                "<d:sync-collection/>",
            ],
            Kind::AddressBook => &[
                "<card:addressbook-multiget/>",
                "<card:addressbook-query/>",
                "<d:sync-collection/>",
            ],
        };
        list.iter().fold(String::new(), |mut out, report| {
            let _ = write!(
                out,
                "<d:supported-report><d:report>{report}</d:report></d:supported-report>"
            );
            out
        })
    }
}
