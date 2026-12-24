//! LosOS Cloud's GraphQL APIs: `/cloud/api/graphql` for the signed-in person,
//! `/kb/api/graphql` for a reader of a knowledge base's site. Each field names
//! its route in `backend/graphql-{cloud,kb}/`, and the routes answer only from
//! inside: [`Door`] shuts out all but the few that carry file bytes (`kept.json`).

mod courier;
mod door;
mod endpoint;
mod inner;

pub use door::Door;
pub(crate) use endpoint::{Asker, Endpoint};

/// The schemas in the tree.
pub enum Api {
    Cloud,
    Sites,
}

impl Api {
    /// The door of this API.
    #[must_use]
    pub fn door(&self) -> Door {
        match self {
            Api::Cloud => Door::new(
                "/cloud/api",
                concat!(
                    include_str!("../../graphql-cloud/account.graphql"),
                    include_str!("../../graphql-cloud/boards.graphql"),
                    include_str!("../../graphql-cloud/calendar.graphql"),
                    include_str!("../../graphql-cloud/calendar-events.graphql"),
                    include_str!("../../graphql-cloud/contacts.graphql"),
                    include_str!("../../graphql-cloud/files.graphql"),
                    include_str!("../../graphql-cloud/mesh.graphql"),
                    include_str!("../../graphql-cloud/note-types.graphql"),
                    include_str!("../../graphql-cloud/notes.graphql"),
                    include_str!("../../graphql-cloud/office.graphql"),
                    include_str!("../../graphql-cloud/office-types.graphql"),
                    include_str!("../../graphql-cloud/photos.graphql"),
                ),
                include_str!("../../graphql-cloud/kept.json"),
            ),
            Api::Sites => Door::new(
                "/kb/api",
                concat!(
                    include_str!("../../graphql-kb/site.graphql"),
                    include_str!("../../graphql-cloud/note-types.graphql"),
                ),
                include_str!("../../graphql-kb/kept.json"),
            ),
        }
    }
}

#[cfg(test)]
mod tests;
