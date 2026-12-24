//! LosOS Mail's server settings, written into Stalwart over JMAP.
//!
//! Stalwart 1.0 keeps one file on disk, `config.json`, which names its data
//! store; everything else (listeners, caches, the domain, logging) is an
//! object in its own registry, read and written at `/jmap` with the
//! `urn:stalwart:jmap` capability. `modules/mail.nix` writes what a LosOS
//! box needs as a plan, a JSON file in the Nix store, and `losos-mail
//! setup` brings the server in line with it before the first normal start
//! and after every change: it starts Stalwart in recovery mode (a single
//! HTTP listener on loopback, nothing else running), applies the plan and
//! stops it again.
//!
//! **Why before the first start.** A Stalwart that starts normally with no
//! listener objects makes its defaults: SMTP on 25, IMAP on 993 and five
//! more, on every address. It also makes a log file under /var/log, an
//! ASN source on GitHub and a web interface it downloads from GitHub. The
//! plan makes each of these first, so none of the defaults is ever made.
//!
//! **The plan.** A list of entries, each for one object type:
//!
//! - `singleton`: the one object of the type; `value` holds the properties
//!   to set.
//! - `items` with `key`: objects found by the value of their `key`
//!   property, made when missing and changed where they differ. With
//!   `only`, every other object of the type is destroyed.
//! - `all`: properties every existing object of the type gets.
//!
//! A value `{"$ref": ["x:Domain", "name", "box.home.arpa"]}` stands for the
//! id of that object, found or made by an earlier entry. Applying a plan
//! twice changes nothing the second time.
//!
//! The rules are `losos_mail_core::setup`'s; [`Plan::apply`] sends them.

pub use losos_mail_core::setup::*;

/// The people of a 0.15 server, from its `GET /api/principal`: name and
/// display name of everyone `lososd` could have made there.
#[must_use]
pub fn legacy_people(resp: &serde_json::Value) -> Vec<(String, String)> {
    Legacy::people(resp, |name| crate::people::validate_name(name).is_ok())
}
