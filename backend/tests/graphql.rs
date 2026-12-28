//! `/api/graphql` on a real `lososd`: a field does exactly what its route
//! does for whoever asks, never more and never less.

#[path = "graphql/companion.rs"]
mod companion;
#[path = "graphql/crowd.rs"]
mod crowd;
#[path = "graphql/daemon.rs"]
mod daemon;
#[path = "graphql/listed.rs"]
mod listed;
#[path = "graphql/login.rs"]
mod login;
#[path = "graphql/nulls.rs"]
mod nulls;
#[path = "graphql/people.rs"]
mod people;
#[path = "graphql/terminal.rs"]
mod terminal;
#[path = "graphql/throttle.rs"]
mod throttle;
