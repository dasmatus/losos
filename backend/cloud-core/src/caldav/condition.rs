//! The conditions a write or a report can fail, as DAV names them.

use super::Kind;
use crate::xml::{Markup, Namespace};
use alloc::format;
use alloc::string::String;

/// A DAV precondition that did not hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condition {
    /// A sync token the box did not give out.
    ValidSyncToken,
    /// The calendar does not take this component.
    SupportedComponent,
    /// A write into a subscribed calendar, whose events only its feed
    /// changes.
    NeedPrivileges,
    /// Not an iCalendar object, or not a vCard.
    ValidData(Kind),
    /// The object at this address has the same UID.
    NoUidConflict(Kind, String),
}

impl Condition {
    fn element(&self) -> String {
        match self {
            Condition::ValidSyncToken => "<d:valid-sync-token/>".into(),
            Condition::SupportedComponent => "<cal:supported-calendar-component/>".into(),
            Condition::NeedPrivileges => "<d:need-privileges/>".into(),
            Condition::ValidData(Kind::Calendar) => "<cal:valid-calendar-data/>".into(),
            Condition::ValidData(Kind::AddressBook) => "<card:valid-address-data/>".into(),
            Condition::NoUidConflict(kind, address) => {
                let inner = Markup::href(address);
                match kind {
                    Kind::Calendar => format!("<cal:no-uid-conflict>{inner}</cal:no-uid-conflict>"),
                    Kind::AddressBook => {
                        format!("<card:no-uid-conflict>{inner}</card:no-uid-conflict>")
                    }
                }
            }
        }
    }

    /// The failure's body: `<d:error><p:cond/></d:error>`.
    #[must_use]
    pub fn document(&self) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<d:error {}>{}</d:error>"#,
            Namespace::declarations(),
            self.element()
        )
    }
}
