//! The edge's GraphQL (`POST /graphql`) against its own routes: who is let
//! in, that the schema and `kept.json` together are the served routes, and
//! that a field answers what its route does.

#[path = "graph/admission.rs"]
mod admission;
#[path = "graph/ci.rs"]
mod ci;
#[path = "graph/exit.rs"]
mod exit;
#[path = "graph/llm.rs"]
mod llm;
#[path = "graph/market.rs"]
mod market;
#[path = "graph/mesh.rs"]
mod mesh;
#[path = "graph/money.rs"]
mod money;
#[path = "graph/requests.rs"]
mod requests;
#[path = "graph/shed.rs"]
mod shed;
#[path = "graph/sources.rs"]
mod sources;
#[path = "graph/t3code.rs"]
mod t3code;
#[path = "graph/table.rs"]
mod table;
#[path = "graph/twin.rs"]
mod twin;

pub mod common;
