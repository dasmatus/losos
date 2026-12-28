//! What a box sees of its own name, and whether another box holds it.
//!
//! Two signs say so. On the LAN, systemd-resolved hears another box answer
//! for `<name>.local` and publishes this one under a suffixed name instead.
//! On an edge, `/register` refuses the hostname with a 409.

use alloc::string::{String, ToString};

/// What the box sees of its own name, read fresh on each scan.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(running, refused), build)]
pub struct Sighting {
    /// The running system's host name, `/etc/hostname`.
    running: String,
    /// The name systemd-resolved publishes on the LAN (`LLMNRHostname`).
    published: Option<String>,
    /// The hostname an edge refused as held by another box.
    refused: Option<String>,
}

impl Sighting {
    /// From the text of `/etc/hostname`, the published name, and the text of
    /// the file an edge's refusal lands in; `None` is a file not there.
    #[must_use]
    pub fn read(hostname: Option<&str>, published: Option<String>, refusal: Option<&str>) -> Self {
        Self {
            running: hostname.unwrap_or_default().trim().to_string(),
            published,
            refused: refusal
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string),
        }
    }

    /// Whether another box holds the running name, on the LAN or on an edge.
    #[must_use]
    pub fn clashes(&self) -> bool {
        let on_lan = self
            .published
            .as_deref()
            .is_some_and(|name| !name.is_empty() && name != self.running);
        let on_edge = self.refused.as_deref().is_some_and(|name| {
            name.strip_prefix(&self.running)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        });
        on_lan || on_edge
    }
}
