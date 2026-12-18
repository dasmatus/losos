//! A person adding and removing their own second factors, from the
//! account pane through `/auth/api/`. Each change asks for a session past
//! any second step and a password typed again within five minutes, in
//! place of the one-time code Authelia mailed.

pub mod app;
pub mod gate;
pub mod listing;
pub mod passkeys;
