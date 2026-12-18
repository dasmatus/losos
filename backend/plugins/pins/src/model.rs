//! What the owner pinned to the admin page's sidebar.
//!
//! A pin is a reference, never a link: an app tile of the Overview by its
//! id in the page's catalogue, an app installed from the Apps search by its
//! release name, a file or folder in LosOS Cloud by its file id and path,
//! a repository on LosOS Repos by owner and name, or an issue or a project
//! of LosOS Repos's tracker by its key. The page turns each one
//! into an address (`admin-ui/app/src/lib/pins.ts`), so nothing stored here
//! can send a click anywhere but this box. The list is ordered, and the
//! order is the owner's: `PUT /api/pins` replaces it whole, which is also
//! how a pin moves.
//!
//! Like the look, the list is appliance state beside `state.json`, so a
//! phone and a laptop show the same sidebar, and writing it starts no
//! rebuild. The two lists the picker pins from (LosOS Cloud's files and
//! LosOS Repos's repositories) are still lososd's own, `pins.rs` there.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// How many pins the sidebar keeps. A sidebar of more is a second app grid.
pub const MAX_PINS: usize = 24;
/// Longest catalogue id of a LosOS Cloud app.
pub const MAX_APP_ID_CHARS: usize = 24;

/// One thing on the sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Pin {
    /// An app tile of the Overview, by its id in the page's catalogue
    /// (`admin-ui/app/src/lib/apps.ts`): the apps of LosOS Cloud, LosOS
    /// Git and this page's settings.
    Tile { app: String },
    /// An app installed from the Apps search, by release name.
    App { release: String },
    /// A file or folder in LosOS Cloud. `id` opens it; `path` names it.
    File { id: u64, path: String, folder: bool },
    /// A repository on LosOS Repos.
    Repo { owner: String, name: String },
    /// An issue of LosOS Repos's tracker, by its key (`LOS-12`).
    Issue { key: String },
    /// A project of LosOS Repos's tracker, by its key (`LOS`).
    Project { key: String },
}

impl Pin {
    /// What makes two pins the same pin.
    fn key(&self) -> String {
        match self {
            Pin::Tile { app } => format!("tile:{app}"),
            Pin::App { release } => format!("app:{release}"),
            Pin::File { id, .. } => format!("file:{id}"),
            Pin::Repo { owner, name } => format!("repo:{owner}/{name}"),
            Pin::Issue { key } => format!("issue:{key}"),
            Pin::Project { key } => format!("project:{key}"),
        }
    }
}

/// The document on disk, `pins.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pins {
    pub pins: Vec<Pin>,
}

/// Where the list lives: the file, or memory in the tests.
pub trait Store {
    /// The list, or an empty one when there is none yet or it does not
    /// parse: a damaged file costs the owner their pins, not the page.
    fn load(&mut self) -> Pins;
    /// Writes the list.
    ///
    /// # Errors
    /// What is wrong with it, or why it could not be stored.
    fn save(&mut self, pins: &Pins) -> anyhow::Result<()>;
}

/// A request the owner can fix by sending a different one; the plugin
/// answers it as a 400 carrying the sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(pub String);

impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Invalid {}

fn invalid<T>(message: impl Into<String>) -> anyhow::Result<T> {
    Err(anyhow::Error::new(Invalid(message.into())))
}

fn render(pins: &Pins) -> Value {
    json!({ "pins": pins.pins, "limit": MAX_PINS })
}

/// Read a `PUT /api/pins` body: `{"pins": [...]}`.
///
/// # Errors
/// What is wrong with it, or why it could not be stored.
pub fn parse_pins(doc: &Value) -> anyhow::Result<Vec<Pin>> {
    let Some(list) = doc.get("pins").and_then(Value::as_array) else {
        return invalid("Send the pins as a list under \"pins\".");
    };
    list.iter()
        .map(|item| {
            serde_json::from_value::<Pin>(item.clone()).map_err(|_| {
                anyhow::Error::new(Invalid("That is not a pin this box knows.".into()))
            })
        })
        .collect()
}

/// Check one pin's fields.
///
/// # Errors
/// What is wrong with it, or why it could not be stored.
pub fn validate_pin(pin: &Pin) -> anyhow::Result<()> {
    match pin {
        Pin::Tile { app } => {
            let ok = !app.is_empty()
                && app.chars().count() <= MAX_APP_ID_CHARS
                && app.chars().all(|c| c.is_ascii_lowercase());
            if !ok {
                return invalid("That is not an app on the Overview.");
            }
        }
        Pin::App { release } => {
            if !losos_names::release(release) {
                return invalid("That is not the name of an installed app.");
            }
        }
        Pin::File { id, path, .. } => {
            if *id == 0 {
                return invalid("That file has no id in LosOS Cloud.");
            }
            validate_path(path)?;
            if path == "/" {
                return invalid("Pin a folder inside LosOS Cloud, not the whole of it.");
            }
        }
        Pin::Repo { owner, name } => {
            if !losos_names::repo_part(owner) || !losos_names::repo_part(name) {
                return invalid("That is not a repository on LosOS Repos.");
            }
        }
        Pin::Issue { key } => {
            let ok = key
                .split_once('-')
                .is_some_and(|(project, n)| project_key(project) && issue_number(n));
            if !ok {
                return invalid("That is not an issue on LosOS Repos.");
            }
        }
        Pin::Project { key } => {
            if !project_key(key) {
                return invalid("That is not a project on LosOS Repos.");
            }
        }
    }
    Ok(())
}

/// A tracker project's key: two to six capitals or digits, a capital
/// first, as LosOS Repos makes them (`forge::tracker::valid_project_key`).
fn project_key(k: &str) -> bool {
    (2..=6).contains(&k.len())
        && k.starts_with(|c: char| c.is_ascii_uppercase())
        && k.chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

/// An issue's number in its project: no sign, no leading zero.
fn issue_number(n: &str) -> bool {
    (1..=9).contains(&n.len()) && !n.starts_with('0') && n.chars().all(|c| c.is_ascii_digit())
}

/// A path inside LosOS Cloud: from the top (`/`), no empty, `.` or `..`
/// part, nothing that is not printable.
///
/// # Errors
/// What is wrong with it, or why it could not be stored.
pub fn validate_path(path: &str) -> anyhow::Result<()> {
    if losos_names::cloud_path(path) {
        Ok(())
    } else {
        invalid("That is not a folder in LosOS Cloud.")
    }
}

/// `GET /api/pins`.
pub fn cmd_pins(s: &mut impl Store) -> Value {
    render(&s.load())
}

/// `PUT /api/pins`: the whole list, in the owner's order.
///
/// # Errors
/// What is wrong with it, or why it could not be stored.
pub fn cmd_put_pins(s: &mut impl Store, pins: &[Pin]) -> anyhow::Result<Value> {
    if pins.len() > MAX_PINS {
        return invalid(format!("The sidebar keeps {MAX_PINS} pins at most."));
    }
    let mut seen = std::collections::HashSet::new();
    for pin in pins {
        validate_pin(pin)?;
        if !seen.insert(pin.key()) {
            return invalid("That is pinned already.");
        }
    }
    let doc = Pins {
        pins: pins.to_vec(),
    };
    s.save(&doc)?;
    Ok(render(&doc))
}

#[cfg(test)]
mod tests;
