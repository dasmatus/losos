//! How each tool starts `losos` as its server.

use super::{Launch, Shape, NAME};
use serde_json::{json, Value};

impl Launch {
    /// `losos mcp --host <url>`, by the program's full path: a desktop app
    /// is started with whatever PATH the desktop has, which is often not
    /// the shell's.
    #[must_use]
    pub fn for_host(program: &str, url: &str) -> Launch {
        Launch {
            command: program.to_string(),
            args: vec!["mcp".into(), "--host".into(), url.into()],
        }
    }

    /// The entry in a tool's settings.
    pub(super) fn entry(&self, shape: Shape) -> Value {
        match shape {
            Shape::Plain => json!({ "command": self.command, "args": self.args }),
            Shape::Typed(kind) => {
                json!({ "type": kind, "command": self.command, "args": self.args })
            }
            Shape::Opencode => {
                let mut command = vec![self.command.clone()];
                command.extend(self.args.iter().cloned());
                json!({ "type": "local", "command": command, "enabled": true })
            }
        }
    }

    /// The `mcpServers` a plugin or extension carries.
    pub(super) fn servers(&self) -> Value {
        json!({ NAME: { "command": self.command, "args": self.args } })
    }
}
