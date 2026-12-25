//! The whole way: the shim, the registrar's own door on a running edge, and
//! a worker on each box with the secret `t3code-secret` makes. Only the
//! tunnel is left out: each worker listens where its box's tunnel would end.

mod edge;
mod sessions;
mod stage;
mod worker;
