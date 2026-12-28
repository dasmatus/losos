//! Who the token is, as the box's `whoami` field says.

use alloc::string::String;

use serde_json::Value;

/// The person a local tool acts for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    name: String,
    admin: bool,
    agent: bool,
}

impl Caller {
    /// Reads `whoami`. The spare key is an administrator with no name and
    /// owns what it registers as `admin`; anyone else without a name could
    /// own nothing.
    #[must_use]
    pub fn of(me: &Value) -> Option<Self> {
        let admin = me["admin"].as_bool().unwrap_or(false);
        let name = match me["name"].as_str().unwrap_or("") {
            "" if admin => "admin",
            "" => return None,
            named => named,
        };
        Some(Self {
            name: name.into(),
            admin,
            agent: me["companion"] == true,
        })
    }

    /// The name they sign in with.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether they are one of the box's administrators.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        self.admin
    }

    /// Whether it is one of the person's AI tools that calls, and not the
    /// person.
    pub(crate) fn is_agent(&self) -> bool {
        self.agent
    }
}
