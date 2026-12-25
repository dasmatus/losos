//! The box's GraphQL schema as text, joined from `backend/graphql/` by
//! `build.rs`, and the whole operation of each of its fields.

use losos_agents_core::{Catalogue, Operation};
use losos_graph::Operations;

/// The schema's files, one after the other.
pub struct GraphText;

impl GraphText {
    /// The text of every `.graphql` file.
    #[must_use]
    pub fn whole() -> &'static str {
        include_str!(concat!(env!("OUT_DIR"), "/schema.graphql"))
    }

    /// The operation of each root field. Reading them parses the whole
    /// schema, so a caller keeps what it gets.
    /// # Panics
    /// When the schema does not parse, which the tests here rule out before
    /// a build ships.
    #[must_use]
    pub fn operations() -> Operations {
        Operations::parse(GraphText::whole()).expect("backend/graphql/ parses")
    }

    /// The tools for AI agents, each with the field it is called as.
    #[must_use]
    pub fn catalogue() -> Catalogue {
        let operations = GraphText::operations();
        Catalogue::load(|field| {
            operations.get(field).map(|found| Operation {
                reads: found.reads,
                document: found.document.clone(),
                arguments: found.arguments.clone(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::GraphText;

    #[test]
    fn a_field_has_its_whole_operation() {
        assert!(GraphText::operations().get("tagView").is_some());
    }
}
