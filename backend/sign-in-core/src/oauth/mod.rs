//! LosOS Login as an OAuth 2.0 provider: its clients, its codes and
//! tokens, who may approve a client, its errors and its approval page.

pub mod client_entry;
pub mod clients;
pub mod codes;
pub mod digest;
pub mod policy;
pub mod problem;
pub mod screen;
pub mod waiting;
