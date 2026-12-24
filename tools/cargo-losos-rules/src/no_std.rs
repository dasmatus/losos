//! Rule 8: a crate is `#![no_std]`, or its manifest says why it is not.

use syn::Item;

use crate::attrs::Attributes;
use crate::rule::{Finding, Rule};
use crate::workspace::Member;

/// One crate root, a library's or a program's.
pub(crate) struct CrateRoot<'a>(pub(crate) &'a str);

impl CrateRoot<'_> {
    /// Whether it says `#![no_std]`. Under `cfg_attr` it does not count: a
    /// feature or a test build would bring std back unseen.
    pub(crate) fn is_no_std(&self) -> bool {
        syn::parse_file(self.0)
            .is_ok_and(|file| file.attrs.iter().any(|attr| attr.path().is_ident("no_std")))
    }
}

/// Checks one member's manifest against its crate roots.
pub(crate) struct NoStdCheck;

impl NoStdCheck {
    /// `roots` is one answer of [`CrateRoot::is_no_std`] per library or
    /// program of `member`.
    pub(crate) fn check(member: &Member, roots: &[bool]) -> Vec<Finding> {
        let all = roots.iter().all(|no_std| *no_std);
        let what = match member.std_reason() {
            Some("") => "`std` in [package.metadata.losos] gives no reason",
            Some(_) if all => "says why it needs std, but every root is `#![no_std]`",
            None if !all => {
                "no `#![no_std]`, and no `std = \"why\"` under [package.metadata.losos]"
            }
            Some(_) | None => return Vec::new(),
        };
        vec![Finding::new(Rule::NoStd, what)]
    }

    /// `extern crate std` outside test code, which would undo the attribute.
    pub(crate) fn brings_std_back(item: &Item) -> bool {
        match item {
            Item::ExternCrate(node) => {
                node.ident == "std" && !Attributes(&node.attrs).is_cfg_test()
            }
            _ => false,
        }
    }
}
