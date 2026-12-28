//! `OpenPGP` keys without the `OpenPGP`: where a key for an address is
//! looked for, how it is published and learned, and what the page is told.
//! Reading the keys themselves is rPGP's, in lososd (`mail_pgp`).

mod autocrypt;
mod facts;
mod keyserver;
mod matches;
mod mine;
mod peers;
mod percent;
mod person;
mod public_name;
mod vcard;
mod wkd;

pub use autocrypt::Autocrypt;
pub use facts::KeyFacts;
pub use keyserver::{Fetch, Keyserver};
pub use matches::{Found, Matches, Source};
pub use mine::Mine;
pub use peers::{Peer, Peers};
pub use percent::Percent;
pub use person::Person;
pub use public_name::PublicName;
pub use vcard::Vcard;
pub use wkd::Wkd;
