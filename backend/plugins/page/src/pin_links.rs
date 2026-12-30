//! The sidebar's pins as links (lib/pins.ts's viewPin), for the pages drawn
//! without a script.

use crate::i18n::Messages;
use crate::icons;
use crate::shell::{self, NavEntry};
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use serde_json::Value;

/// What turns a pin into a link. An app or a service opens on its own port;
/// without the box's list of them its pin leads to the Store.
#[derive(Debug, Clone)]
pub struct PinLinks<'m> {
    messages: &'m Messages,
    /// The answer of `GET /api/services`.
    running: Value,
    /// Where the browser reached the box: `https://losos.local`.
    origin: String,
}

/// One pin as a link: its key, its label, its icon and its address.
type Link = (String, String, &'static str, String);

impl<'m> PinLinks<'m> {
    #[must_use]
    pub fn new(messages: &'m Messages) -> Self {
        Self {
            messages,
            running: Value::Null,
            origin: String::new(),
        }
    }

    #[must_use]
    pub fn with_running(mut self, running: Value) -> Self {
        self.running = running;
        self
    }

    #[must_use]
    pub fn with_origin(mut self, origin: String) -> Self {
        self.origin = origin;
        self
    }

    /// Whether one of `pins` opens on a port of its own.
    #[must_use]
    pub fn open_a_port(pins: &Value) -> bool {
        Self::rows(&pins["pins"])
            .iter()
            .any(|pin| matches!(pin["kind"].as_str(), Some("app" | "service")))
    }

    /// Where a page on `port` of the box answers, on the name the browser
    /// reached it by. The page speaks plain HTTP on the LAN.
    #[must_use]
    pub fn page(origin: &str, port: &Value) -> Option<String> {
        let port = port.as_u64()?;
        let host = origin.split("://").nth(1)?;
        let name = match host.rsplit_once(':') {
            Some((name, digits)) if digits.bytes().all(|byte| byte.is_ascii_digit()) => name,
            _ => host,
        };
        (!name.is_empty()).then(|| format!("http://{name}:{port}/"))
    }

    /// The links for `GET /api/pins`, without a pin nobody can open.
    #[must_use]
    pub fn of(&self, pins: &Value) -> Vec<NavEntry> {
        Self::rows(&pins["pins"])
            .iter()
            .filter_map(|pin| self.link(pin))
            .map(|(key, label, glyph, href)| {
                NavEntry::default()
                    .with_key(key)
                    .with_href(Some(href))
                    .with_label(label)
                    .with_glyph(glyph)
            })
            .collect()
    }

    fn rows(list: &Value) -> &[Value] {
        list.as_array().map_or_default(Vec::as_slice)
    }

    fn link(&self, pin: &Value) -> Option<Link> {
        let text = |key: &str| pin[key].as_str().unwrap_or_default();
        match pin["kind"].as_str()? {
            "tile" => self.tile(text("app")),
            "app" => Some(self.deployed(format!("app:{}", text("release")), text("release"))),
            "service" => {
                let label = self.messages.t("store.kind.service");
                Some(self.deployed(format!("service:{}", text("install")), &label))
            }
            "file" => Self::file(pin),
            "repo" => Some(Self::repo(text("owner"), text("name"))),
            "issue" => Some(Self::tracker("issue", text("key"), icons::TASK_DONE_01, "")),
            "project" => Some(Self::tracker(
                "project",
                text("key"),
                icons::TASK_DAILY_01,
                "p/",
            )),
            _ => None,
        }
    }

    fn tile(&self, app: &str) -> Option<Link> {
        let (glyph, to) = match app {
            "files" => (icons::FOLDER_01, "/cloud/files".to_string()),
            "photos" => (icons::IMAGE_02, "/cloud/photos".to_string()),
            "code" => (icons::GIT_BRANCH, "/repos/".to_string()),
            "issues" => (icons::TASK_DONE_01, "/repos/issues".to_string()),
            "settings" => (icons::SETTINGS_01, shell::href("/settings")),
            _ => return None,
        };
        let label = self.messages.t(&format!("apps.{app}.name"));
        Some((format!("tile:{app}"), label, glyph, to))
    }

    /// An app or a service, under the name and port the box gave it.
    fn deployed(&self, key: String, unnamed: &str) -> Link {
        let row = Self::rows(&self.running["services"])
            .iter()
            .find(|row| row["key"] == key.as_str());
        let label = row.and_then(|row| row["name"].as_str()).unwrap_or(unnamed);
        let page = row
            .filter(|row| row["state"] == "running")
            .and_then(|row| Self::page(&self.origin, &row["frontPort"]));
        let href = page.unwrap_or_else(|| shell::href("/apps"));
        (key, label.to_string(), icons::PACKAGE, href)
    }

    fn file(pin: &Value) -> Option<Link> {
        let id = pin["id"].as_u64()?;
        let path = pin["path"].as_str().unwrap_or_default();
        let trimmed = path.trim_end_matches('/');
        let name = trimmed.rsplit('/').next().filter(|name| !name.is_empty());
        let glyph = if pin["folder"] == true {
            icons::FOLDER_01
        } else {
            icons::FILE_01
        };
        Some((
            format!("file:{id}"),
            name.unwrap_or(trimmed).to_string(),
            glyph,
            format!("/cloud/files?fileid={id}"),
        ))
    }

    fn repo(owner: &str, name: &str) -> Link {
        (
            format!("repo:{owner}/{name}"),
            name.to_string(),
            icons::GIT_BRANCH,
            format!("/repos/{}/{}", Self::encode(owner), Self::encode(name)),
        )
    }

    fn tracker(kind: &str, key: &str, glyph: &'static str, sub: &str) -> Link {
        (
            format!("{kind}:{key}"),
            key.to_string(),
            glyph,
            format!("/repos/issues/{sub}{}", Self::encode(key)),
        )
    }

    fn encode(text: &str) -> String {
        text.bytes()
            .map(|byte| {
                if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                    (byte as char).to_string()
                } else {
                    format!("%{byte:02X}")
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
