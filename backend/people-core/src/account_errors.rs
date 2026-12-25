//! Why a request about the owner's account cannot be served right now.
//! Typed so the HTTP layer answers with the sentence and the right status
//! instead of an opaque 500.

use alloc::string::String;

/// Something the request needs is not up yet: LosOS Cloud or LosOS Repos
/// still starting, or sign-in not set up. A 503 with a `Retry-After`: it
/// resolves itself, and nothing was changed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(why), get, new)]
#[error("not ready yet: {0}")]
pub struct NotReady(String);

/// A claim on a box that already has an owner. A 409, and the wizard shows
/// the sentence.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("this box has already been set up")]
pub struct AlreadyClaimed;

/// The password was checked and is wrong. A 401, which the page treats as
/// "try again" and the daemon's throttle counts like a bad token.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("that password was not accepted")]
pub struct WrongPassword;

/// Too many wrong passwords from this address lately, and no other is
/// checked yet. A 429, so the page can say "wait" rather than "wrong".
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("too many attempts; this address has to wait a while")]
pub struct Throttled;

/// LosOS Repos is off on this box, so there is no account to make a token
/// for. A 409: the request is fine, the box is not set up for it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("LosOS Repos is off on this box")]
pub struct GitOff;
