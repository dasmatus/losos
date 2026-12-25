//! The log reader's rules: who may read the log, the sign-in with the spare
//! key, the page without JavaScript, and the question it puts to lososd
//! about the person asking. `losos_ctl::logs` does the I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod answer;
mod asked;
mod caller;
mod form;
mod key;
mod question;
mod screen;

pub use answer::Answer;
pub use asked::Asked;
pub use caller::Caller;
pub use form::KeyForm;
pub use key::SpareKey;
pub use question::Question;
pub use screen::{Look, Screen, Shown};
