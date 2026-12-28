//! The computers joined to the box: what it knows of each, what each is
//! told, and the wipe order.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// What this box knows of one joined computer, by its directory id, from
/// the first time it checked in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set, edit(wiped))]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// Its name in the directory.
    #[serde(default)]
    name: String,
    /// When it last checked in, seconds since the epoch.
    #[serde(default)]
    seen: Option<u64>,
    /// When it confirmed the wipe order, which it carries out next.
    #[serde(default)]
    wiped: Option<u64>,
    /// Its own Tor address, when it has one, which its check-ins carry.
    #[serde(default)]
    onion: Option<String>,
}

/// A duress code was entered somewhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(id, at), build)]
#[serde(rename_all = "camelCase")]
pub struct Wipe {
    /// Names this order, so a computer that confirmed it once is not asked
    /// again by a later one.
    id: String,
    /// When it was entered.
    at: u64,
    /// The computer it was entered on.
    from: String,
}

/// What a computer that checked in is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(on, full, duress, wipe, peers), take(duress, wipe), build)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    on: bool,
    full: bool,
    since: u64,
    /// The duress code's hash, while the full form is on.
    duress: Option<String>,
    /// A wipe order this computer has not confirmed yet.
    wipe: Option<String>,
    /// While schizo mode is on, where the box and every other computer of
    /// the owner's can be reached on Tor.
    peers: Vec<Peer>,
}

/// One device's Tor address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(id, onion), build)]
#[serde(rename_all = "camelCase")]
pub struct Peer {
    /// `box`, or the computer's directory id.
    id: String,
    name: String,
    onion: String,
}

/// What a reported duress code did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reported {
    /// It was not the code; nothing happened.
    Wrong,
    /// It was, and this is the first report: the order goes out now.
    Wipe,
    /// It was, and an order was already out.
    Already,
}
