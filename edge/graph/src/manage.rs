//! The schema of the edge's own manage page (`graphql-manage/`): the boxes,
//! the statistics and the gateway's settings. The registrar serves it at
//! [`ManageGraph::path`] to whoever holds the manage key; no box asks it.

use losos_graph::{BadSchema, Schema};

/// The manage page's schema files.
pub enum ManageGraph {}

impl ManageGraph {
    /// Where an edge serves it, below the registrar's address.
    #[must_use]
    pub fn path() -> &'static str {
        "/manage/api/graphql"
    }

    /// The `.graphql` files as one text.
    #[must_use]
    pub fn text() -> &'static str {
        concat!(
            include_str!("../graphql-manage/admins.graphql"),
            include_str!("../graphql-manage/boxes.graphql"),
            include_str!("../graphql-manage/fleet.graphql"),
            include_str!("../graphql-manage/people.graphql"),
            include_str!("../graphql-manage/gateway.graphql"),
            include_str!("../graphql-manage/netboot.graphql"),
            include_str!("../graphql-manage/cluster.graphql"),
            include_str!("../graphql-manage/settings.graphql"),
        )
    }

    /// The routes that stay as they are, in the shape of
    /// [`crate::EdgeGraph::kept`].
    #[must_use]
    pub fn kept() -> &'static str {
        include_str!("../graphql-manage/kept.json")
    }

    /// The schema, ready to run.
    /// # Errors
    /// When the files make no schema, which the registrar's tests rule out.
    pub fn schema() -> Result<Schema, BadSchema> {
        Schema::parse(ManageGraph::text())
    }
}
