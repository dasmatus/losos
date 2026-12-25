//! The edge's GraphQL schema (`graphql/`), as the registrar serves it at
//! [`EdgeGraph::path`] and as a box asks it: [`EdgeGraph::ask`] turns a call
//! of one of the edge's routes into a request, [`Ask::read`] its answer back
//! into the route's. An edge without GraphQL reads as [`Reply::NoGraph`].

mod ask;
mod manage;
mod shape;
mod who;

pub use ask::{Ask, Reply};
pub use losos_graph::BadSchema;
pub use manage::ManageGraph;
pub use who::{Signed, Who};

use losos_graph::Schema;
use serde_json::Value;
use shape::Shapes;

/// The schema, ready to serve and to ask.
#[derive(Clone)]
pub struct EdgeGraph {
    schema: Schema,
    shapes: Shapes,
}

impl EdgeGraph {
    /// Where an edge serves it, below the registrar's address.
    #[must_use]
    pub fn path() -> &'static str {
        "/graphql"
    }

    /// The `.graphql` files as one text.
    #[must_use]
    pub fn text() -> &'static str {
        concat!(
            include_str!("../graphql/box.graphql"),
            include_str!("../graphql/mesh.graphql"),
            include_str!("../graphql/domains.graphql"),
            include_str!("../graphql/market.graphql"),
            include_str!("../graphql/account.graphql"),
            include_str!("../graphql/money.graphql"),
            include_str!("../graphql/work.graphql"),
            include_str!("../graphql/goods.graphql"),
            include_str!("../graphql/t3code.graphql"),
        )
    }

    /// The routes that stay as they are, each with its reason: JSON,
    /// `{"about", "kept": {"METHOD /path": "reason"}}`.
    #[must_use]
    pub fn kept() -> &'static str {
        include_str!("../graphql/kept.json")
    }

    /// The edge's schema.
    /// # Errors
    /// When the files make no schema, which this crate's tests rule out.
    pub fn new() -> Result<EdgeGraph, BadSchema> {
        Ok(EdgeGraph {
            schema: Schema::parse(EdgeGraph::text())?,
            shapes: Shapes::read(EdgeGraph::text())?,
        })
    }

    #[must_use]
    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    /// The request that calls `method path` with `body` as `who`, or `None`
    /// for a route that is not in the schema. Credentials in `body`, as the
    /// routes take them, are left out: `who` signs the request.
    #[must_use]
    pub fn ask(&self, method: &str, path: &str, body: &Value, who: Who<'_>) -> Option<Ask> {
        let (name, _) = self
            .schema
            .routes()
            .iter()
            .find(|(_, route)| *route.method() == method && *route.pattern() == path)?;
        self.shapes.ask(name, body, who)
    }
}

#[cfg(test)]
mod tests;
