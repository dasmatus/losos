//! A GraphQL API over the routes a service already has. The schema is
//! written in `.graphql` files; each field of `Query` and `Mutation` names
//! its route with `@route(is: "GET /api/state")`, and calling the field
//! calls the route, so what a caller may do is decided in one place.

mod allowance;
mod answer;
mod argued;
mod builder;
mod bulk;
mod declared;
mod field;
mod fit;
mod inputs;
mod operation;
mod place;
mod price;
mod request;
mod route;
mod schema;
mod size;

pub use allowance::Allowance;
pub use answer::Answer;
pub use builder::BadSchema;
pub use operation::{Operation, Operations};
pub use request::{Asked, Refused};
pub use route::{Call, Payload, Route};
pub use schema::{Carried, Carrier, Schema};

#[cfg(test)]
mod tests;
