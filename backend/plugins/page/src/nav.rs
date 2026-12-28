//! The sidebar a person sees (components/app-sidebar.tsx's TREE), read from
//! `GET /api/me`, for the basic plugin and the log reader (backend/src/logs/).

use crate::shell::{self, NavEntry};
use crate::{i18n::Messages, icons, store_view::StoreView};
use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};
use serde_json::Value;

mod folds;
mod me;
pub use me::{Accent, Me, SignIn};

/// The panes in the script page's order (screens/settings/panes.ts), with
/// their icon and the section of backend/sections.json each works in.
pub const PANES: &[(&str, &str, &str)] = &[
    ("storage", icons::HARD_DRIVE, "storage"),
    ("mesh", icons::SHARE_08, "admin"),
    ("market", icons::SHOPPING_CART_01, "market"),
    ("machines", icons::COMPUTER_CLOUD, "market"),
    ("apps", icons::LAYOUT_GRID, "apps"),
    ("statistics", icons::CHART_LINE_DATA_01, "apps"),
    ("network", icons::GLOBE_02, "network"),
    ("look", icons::PAINT_BOARD, "look"),
    ("hardware", icons::CPU, "admin"),
    ("security", icons::SHIELD_01, "admin"),
    ("account", icons::USER_CIRCLE, "account"),
    ("users", icons::USER_MULTIPLE, "admin"),
    ("moderation", icons::FLAG_02, "moderation"),
    ("access", icons::KEY_01, "access"),
    ("credentials", icons::LOCK_PASSWORD, "admin"),
    ("problems", icons::ALERT_02, "admin"),
    ("advanced", icons::SLIDERS_HORIZONTAL, "admin"),
    ("history", icons::GIT_COMMIT, "admin"),
    ("logs", icons::COMPUTER_TERMINAL_01, "admin"),
    ("backup", icons::CLOUD_UPLOAD, "backup"),
    ("about", icons::INFORMATION_CIRCLE, "admin"),
    ("reset", icons::ARROW_RELOAD_HORIZONTAL, "admin"),
];

/// Panes that sit at the top level of the address (lib/routes.ts).
const TOP_LEVEL: &[&str] = &["storage", "mesh", "machines", "apps"];

/// The script page's address of a pane.
#[must_use]
pub fn pane_path(pane: &str) -> String {
    if TOP_LEVEL.contains(&pane) {
        format!("/{pane}")
    } else {
        format!("/settings/{pane}")
    }
}

/// The pane a script page's address shows, if it is one.
#[must_use]
pub fn pane_at(path: &str) -> Option<&'static str> {
    let path = path.trim_end_matches('/');
    if path == "/settings" {
        return Some("network");
    }
    PANES
        .iter()
        .map(|(id, _, _)| *id)
        .find(|id| pane_path(id) == path)
}

#[must_use]
pub fn pane_glyph(pane: &str) -> &'static str {
    PANES
        .iter()
        .find(|(id, _, _)| *id == pane)
        .map_or(icons::SETTINGS_01, |p| p.1)
}

/// The sidebar this person sees, with `path` (a script page's address) as
/// the page on screen.
#[must_use]
pub fn nav(me: &Me, m: &Messages, path: &str, office: bool) -> Vec<NavEntry> {
    let pane = pane_at(path);
    let leaf = |id: &str| {
        NavEntry::default()
            .with_key(id.to_string())
            .with_href(Some(shell::href(&pane_path(id))))
            .with_label(m.t(&format!("settings.panes.{id}.label")))
            .with_glyph(pane_glyph(id))
            .with_current(pane == Some(id))
    };
    if me.locked() {
        return vec![leaf("account")];
    }
    let link = |key: &str, to: &str, label: &str, glyph: &'static str| {
        NavEntry::default()
            .with_key(key.to_string())
            .with_href(Some(shell::href(to)))
            .with_label(m.t(label))
            .with_glyph(glyph)
            .with_current(path.trim_end_matches('/') == to.trim_end_matches('/'))
    };
    let mut out = vec![link("overview", "/", "shell.nav.overview", icons::HOME_01)];
    let push_pane =
        |out: &mut Vec<NavEntry>, mut entry: NavEntry, pane_id: &str, children: Vec<NavEntry>| {
            if me.pane_open(pane_id) {
                entry.set_current(pane == Some(pane_id));
                entry.set_children(children);
                out.push(entry);
            } else {
                out.extend(children);
            }
        };
    let apps = link("apps", "/apps", "shell.nav.apps", icons::LAYOUT_GRID);
    let store = StoreView::entries(m, me.admin(), me.pane_open("apps"));
    push_pane(&mut out, apps, "apps", store);
    if office {
        out.push(link(
            "documents",
            "/office",
            "office.files.title",
            icons::DOC_01,
        ));
    }
    let storage = link(
        "storage",
        "/storage",
        "shell.nav.storage",
        icons::HARD_DRIVE,
    );
    push_pane(&mut out, storage, "storage", vec![]);
    let mesh_children: Vec<NavEntry> = ["market", "machines"]
        .into_iter()
        .filter(|id| me.pane_open(id))
        .map(leaf)
        .collect();
    let mesh = link("mesh", "/mesh", "shell.nav.mesh", icons::SHARE_08);
    push_pane(&mut out, mesh, "mesh", mesh_children);
    if me.can_use("lab") {
        out.push(link("lab", "/diagrams", "shell.nav.lab", icons::FLOWCHART));
    }
    for (key, to, label, glyph) in [
        ("chat", "/chat", "shell.nav.chat", icons::BUBBLE_CHAT),
        ("mail", "/mail", "shell.nav.mail", icons::MAIL_01),
        (
            "contacts",
            "/contacts",
            "shell.nav.contacts",
            icons::CONTACT_BOOK,
        ),
        (
            "calendar",
            "/calendar",
            "shell.nav.calendar",
            icons::CALENDAR_03,
        ),
        ("ci", "/ci", "shell.nav.ci", icons::WORKFLOW_SQUARE_01),
    ] {
        if me.shares(key) {
            out.push(link(key, to, label, glyph));
        }
    }
    if let Some(forum) = me.forum_entry(m, path) {
        out.push(forum);
    }
    if let Some(settings) = me.settings_entry(m, leaf) {
        out.push(settings);
    }
    out
}

/// `GET /api/pins` as the sidebar's links (lib/pins.ts's viewPin). An app
/// opens on its own port, which only the script page can read off the
/// address bar, so its pin leads to the Apps pane; an issue shows its key.
#[must_use]
pub fn pins(v: &Value, m: &Messages) -> Vec<NavEntry> {
    let enc = |s: &str| -> String {
        s.bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect()
    };
    let text = |p: &Value, k: &str| p[k].as_str().unwrap_or_default().to_string();
    v["pins"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let (key, label, glyph, href) = match p["kind"].as_str()? {
                "tile" => {
                    let app = text(p, "app");
                    let (glyph, to) = match app.as_str() {
                        "files" => (icons::FOLDER_01, "/cloud/files".to_string()),
                        "photos" => (icons::IMAGE_02, "/cloud/photos".to_string()),
                        "code" => (icons::GIT_BRANCH, "/repos/".to_string()),
                        "issues" => (icons::TASK_DONE_01, "/repos/issues".to_string()),
                        "settings" => (icons::SETTINGS_01, shell::href("/settings")),
                        _ => return None,
                    };
                    (
                        format!("tile:{app}"),
                        m.t(&format!("apps.{app}.name")),
                        glyph,
                        to,
                    )
                }
                "app" => {
                    let release = text(p, "release");
                    (
                        format!("app:{release}"),
                        release,
                        icons::PACKAGE,
                        shell::href("/apps"),
                    )
                }
                "file" => {
                    let path = text(p, "path");
                    let trimmed = path.trim_end_matches('/');
                    let name = trimmed
                        .rsplit('/')
                        .next()
                        .filter(|n| !n.is_empty())
                        .unwrap_or(trimmed)
                        .to_string();
                    let id = p["id"].as_u64()?;
                    let glyph = if p["folder"].as_bool() == Some(true) {
                        icons::FOLDER_01
                    } else {
                        icons::FILE_01
                    };
                    (
                        format!("file:{id}"),
                        name,
                        glyph,
                        format!("/cloud/files?fileid={id}"),
                    )
                }
                "repo" => {
                    let (owner, name) = (text(p, "owner"), text(p, "name"));
                    (
                        format!("repo:{owner}/{name}"),
                        name.clone(),
                        icons::GIT_BRANCH,
                        format!("/repos/{}/{}", enc(&owner), enc(&name)),
                    )
                }
                kind @ ("issue" | "project") => {
                    let key = text(p, "key");
                    let (glyph, sub) = if kind == "issue" {
                        (icons::TASK_DONE_01, "")
                    } else {
                        (icons::TASK_DAILY_01, "p/")
                    };
                    (
                        format!("{kind}:{key}"),
                        key.clone(),
                        glyph,
                        format!("/repos/issues/{sub}{}", enc(&key)),
                    )
                }
                _ => return None,
            };
            Some(
                NavEntry::default()
                    .with_key(key)
                    .with_href(Some(href))
                    .with_label(label)
                    .with_glyph(glyph),
            )
        })
        .collect()
}

/// The phone's tabs (app-sidebar.tsx's TABS): the first four that are there.
pub const TABS: &[&str] = &["overview", "chat", "mail", "apps", "storage", "mesh", "lab"];

#[cfg(test)]
mod tests;
