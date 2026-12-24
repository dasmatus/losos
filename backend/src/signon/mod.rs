//! LosOS Login's own sign-in service, `losos-login`, in place of Authelia.
//!
//! It answers the part of Authelia's API that LosOS uses, at the same paths,
//! so nginx, the admin pages and the no-script pages need no change when a
//! box switches over: `firstfactor`, `logout`, `state`, `user/info`,
//! `health`, and `authz/auth-request`, which nginx asks before each request.
//!
//! It runs as its own user on a Unix socket only nginx's group opens, never
//! inside lososd: a mistake in parsing a cookie here must not be a mistake
//! in a root daemon. It reads the people file lososd writes
//! ([`crate::people`]) and keeps sessions in a SQLite file of its own
//! ([`store`]), each one stored as the SHA-256 of its cookie.
//!
//! The session cookie is host-only: it belongs to the name the person signed
//! in on, so the box needs no list of its own names and no restart when an
//! edge or the owner adds one.

#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::pedantic, clippy::perf, clippy::too_many_lines)]

pub mod audit;
pub mod cookie;
pub mod factor;
pub mod http;
pub mod import;
pub mod known_browsers;
pub mod lifetime;
pub mod live_session;
pub mod manage;
pub mod oauth;
pub mod page;
pub mod passkey;
pub mod passkey_sign_in;
pub mod password_sign_in;
pub mod redirect;
pub mod request_path;
pub mod rules;
pub mod second_step;
pub mod serve;
pub mod service;
pub mod sql;
pub mod store;
pub mod store_rows;
pub mod throttle;
pub mod token;

#[cfg(test)]
mod service_tests;
#[cfg(test)]
mod session_end_tests;
#[cfg(test)]
mod store_tests;
#[cfg(test)]
mod throttle_tests;
