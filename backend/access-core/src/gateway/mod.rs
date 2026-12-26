//! Open gateways: what a box checks before it trusts an edge it does not
//! know with the market. The box fetches, this module judges, and checking
//! the owner's `OpenPGP` signature is the caller's.

pub mod check;
pub mod ekcert;
pub mod eventlog;
pub mod passport;
pub mod pe;
pub mod pin;
pub mod tpm;
pub mod uki;

/// What swtpm and tpm2-tools made, as the tests' known answers.
#[cfg(test)]
#[path = "testdata/tpm_answers.rs"]
pub(crate) mod tpm_answers;
#[cfg(test)]
#[path = "testdata/tpm_keys.rs"]
pub(crate) mod tpm_keys;
