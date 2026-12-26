//! Who is asking: the person LosOS Login signed in.
//!
//! nginx asks LosOS Login before every request under `/calls/api/` and hands
//! the SFU the person it named as `Remote-User` (`modules/calls.nix`), on a
//! socket only nginx can open. That person's Matrix id on this box is
//! `@<name>:<server>`, the id lososd signs chat in with
//! (`backend/src/chat.rs`). A guest's socket gets an empty `Remote-User`
//! and comes in on its invite alone.
//!
//! The SFU admits only people of this box, so a Matrix OpenID token would
//! only repeat what LosOS Login already said.

pub use losos_calls_core::person::{Login, Resolve};

/// The `Remote-User` header of `req`, as nginx set it.
pub(crate) fn remote_user(req: &actix_web::HttpRequest) -> Option<&str> {
    req.headers()
        .get("Remote-User")
        .and_then(|v| v.to_str().ok())
}
