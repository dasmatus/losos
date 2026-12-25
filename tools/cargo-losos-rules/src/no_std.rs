//! Rule 8: a crate is `#![no_std]`, or its manifest says why it is not.

use syn::Item;

use crate::attrs::Attributes;
use crate::rule::{Finding, Rule};
use crate::workspace::Member;

/// One crate root, a library's or a program's.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct CrateRoot<'a>(&'a str);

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
        let any = roots.iter().any(|no_std| *no_std);
        let source = match member.std_reason() {
            Some("") => Some("`std` in [package.metadata.losos] gives no reason"),
            Some(_) if all => Some("says why it needs std, but every root is `#![no_std]`"),
            Some(_) if any => {
                Some("a `#![no_std]` library beside a program with std: give it its own crate")
            }
            None if !all => {
                Some("no `#![no_std]`, and no `std = \"why\"` under [package.metadata.losos]")
            }
            Some(_) | None => None,
        };
        source
            .into_iter()
            .chain(Self::stale_link(member))
            .map(|what| Finding::new(Rule::NoStd, what))
            .collect()
    }

    /// `std-dependency` leaves a crate out of the proof, so it has to start
    /// with the name of a dependency the crate still has.
    fn stale_link(member: &Member) -> Option<&'static str> {
        let link = member.std_link()?;
        let end = link
            .find(|sign: char| !sign.is_ascii_alphanumeric() && !"-_".contains(sign))
            .unwrap_or(link.len());
        (!member.depends_on(&link[..end])).then_some(
            "`std-dependency` in [package.metadata.losos] does not start with one of its dependencies",
        )
    }

    /// `extern crate std` outside test code, which would undo the attribute.
    pub(crate) fn brings_std_back(item: &Item) -> bool {
        match item {
            Item::ExternCrate(node) => {
                node.ident == "std" && !Attributes::new(&node.attrs).is_cfg_test()
            }
            _ => false,
        }
    }
}
