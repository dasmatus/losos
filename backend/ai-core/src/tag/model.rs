//! What is said to the box's own Ollama, over its OpenAI-compatible API on
//! loopback: the request, its stream read back, the tools offered and the
//! names of models. No hosted endpoint and no key.

mod capabilities;
mod endpoint;
mod functions;
mod manner;
mod name;
mod reply;
mod request;
mod stream;
mod tool_calls;

pub use capabilities::Capabilities;
pub use endpoint::Endpoint;
pub use functions::{Function, McpTool};
pub use manner::Manner;
pub use name::ModelName;
pub use reply::{Reply, ToolCall};
pub use request::ChatRequest;
pub use stream::{ModelStream, Progress};
