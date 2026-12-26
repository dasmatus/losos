//! The log reader's rules: the question it puts to lososd about the person
//! asking, and how it reads the answer. `losos_ctl::logs` does the I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod answer;
mod question;

pub use answer::Answer;
pub use question::Question;
