//! LosOS Tag's rules: its areas, assistants, skills and asks, whom a
//! message reaches, what an ask may read, the prompts, and the messages to
//! the model and the MCP servers. `backend/src/tag*` does the I/O.

pub mod area;
pub mod asks;
pub mod assistant;
mod confidentiality;
mod edits;
pub mod grant;
pub mod handoff;
pub mod heard;
pub mod job;
mod limit;
pub mod mcp;
mod mentions;
pub mod mesh;
mod migrate;
pub mod model;
pub mod model_choice;
mod names;
pub mod no_go;
mod plain_text;
pub mod pressure;
pub mod prompts;
pub mod reader;
pub mod reaper;
pub mod rights;
pub mod ring;
pub mod rooms;
pub mod runner;
mod search;
mod seeds;
pub mod skill;
mod skill_owner;
mod slug;
pub mod small_talk;
mod state;
mod system_prompt;
pub mod tool_loop;
pub mod turn_setup;
mod view;

#[cfg(test)]
mod fixtures;

pub use area::Area;
pub use assistant::Assistant;
pub use limit::Limit;
pub use losos_visibility::Visibility;
pub use names::{MatrixUser, TagName};
pub use no_go::NoGo;
pub use plain_text::PlainText;
pub use reader::Reader;
pub use search::{Found, RepoHit, SearchHit};
pub use skill::Skill;
pub use slug::Slug;
pub use state::{Conversation, State};
pub use system_prompt::SystemPrompt;
