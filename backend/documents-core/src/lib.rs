//! What the people of a box keep, as rules without I/O: their calendars and
//! contacts, their small apps, their pins, password rules and profiles.
//! `no_std` + `alloc`: the caller reads the file, opens the socket and says
//! what time it is.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod app_source;
pub mod contacts;
pub mod ical;
pub mod password_rules;
pub mod pictures;
pub mod pins;
pub mod profiles;
pub mod sent;
pub mod user_apps;
pub mod vcard;
