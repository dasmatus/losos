//! What the pages plugin keeps and answers, against a [`Store`], so the
//! rules are tested without a repository.
//!
//! The pages' repository (`/var/lib/losos/pages`, a Git repository of its
//! own, apart from `/etc/nixos`'s) holds, for each page an administrator
//! changed:
//!
//! - `<page>.mdx`, their page;
//! - `defaults/<page>.mdx`, LosOS's default as it was when they saved, so
//!   the editor can say when the default has moved on since;
//!
//! and `style.css`, their stylesheet, and `pages.json`, who saved each and
//! when. A page with no file draws LosOS's default. Every save and reset is
//! a commit by the administrator who made it.

use losos_mdx::page::{page_id_ok, render_page, PageSpec, Registry};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// The largest page an administrator may save.
pub const MAX_PAGE: usize = 256 * 1024;
/// The largest stylesheet.
pub const MAX_STYLE: usize = 256 * 1024;
/// How many commits a page's history lists.
pub const HISTORY: usize = 20;

pub const META_FILE: &str = "pages.json";
pub const STYLE_FILE: &str = "style.css";

/// A request the rules turn down, with the sentence the editor shows.
#[derive(Debug)]
pub struct Invalid(pub String);

impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Invalid {}

/// No such page in `blocks.json`.
#[derive(Debug)]
pub struct NoSuchPage(pub String);

impl std::fmt::Display for NoSuchPage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "there is no page {}", self.0)
    }
}

impl std::error::Error for NoSuchPage {}

/// Who saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    /// The sign-in name, or `spare-key`.
    pub login: String,
    pub name: String,
}

/// One commit of the repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Commit {
    pub commit: String,
    pub at: String,
    pub by: String,
    pub message: String,
}

/// A file to write into the repository, or to take out of it.
pub type Write = (String, Option<String>);

/// The repository and LosOS's own files, as the commands need them.
pub trait Store {
    /// `blocks.json`, as the build wrote it.
    ///
    /// # Errors
    /// Why it was refused, or why the repository failed.
    fn registry(&mut self) -> anyhow::Result<String>;
    /// LosOS's default for a page, as the build wrote it.
    ///
    /// # Errors
    /// Why it was refused, or why the repository failed.
    fn default_source(&mut self, id: &str) -> anyhow::Result<Option<String>>;
    /// A file of the repository.
    ///
    /// # Errors
    /// Why it was refused, or why the repository failed.
    fn read(&mut self, file: &str) -> anyhow::Result<Option<String>>;
    /// Writes and removes files and commits them, with `message`.
    ///
    /// # Errors
    /// Why it was refused, or why the repository failed.
    fn commit(&mut self, writes: &[Write], author: &Author, message: &str) -> anyhow::Result<()>;
    /// The last commits that touched `file`, newest first.
    ///
    /// # Errors
    /// Why it was refused, or why the repository failed.
    fn history(&mut self, file: &str, max: usize) -> anyhow::Result<Vec<Commit>>;
    /// Seconds since the epoch.
    fn now(&mut self) -> u64;
}

/// Who saved a page, and when.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    pub at: String,
    pub by: String,
}

/// `pages.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meta {
    #[serde(default)]
    pub pages: BTreeMap<String, Saved>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Saved>,
    /// Bumped on every save of the stylesheet, for its URL.
    #[serde(default)]
    pub style_version: u64,
}

fn page_file(id: &str) -> String {
    format!("{id}.mdx")
}

fn base_file(id: &str) -> String {
    format!("defaults/{id}.mdx")
}

fn meta(store: &mut dyn Store) -> Meta {
    store
        .read(META_FILE)
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn registry(store: &mut dyn Store) -> anyhow::Result<Registry> {
    let text = store.registry()?;
    Registry::from_json(&text).map_err(|e| anyhow::anyhow!("blocks.json: {e}"))
}

/// The id a route names, if `blocks.json` lists it.
fn known<'r>(registry: &'r Registry, id: &str) -> Result<&'r PageSpec, NoSuchPage> {
    registry
        .page(id)
        .filter(|_| page_id_ok(id))
        .ok_or_else(|| NoSuchPage(id.to_string()))
}

/// `GET /api/pages`: every changed page as its HTML. A page whose file no
/// longer reads is drawn with what still reads; one `blocks.json` no longer
/// lists is left out.
/// # Errors
/// Why it was refused, or why the repository failed.
pub fn cmd_list(store: &mut dyn Store) -> anyhow::Result<Value> {
    let registry = registry(store)?;
    let meta = meta(store);
    let mut pages = serde_json::Map::new();
    for (id, saved) in &meta.pages {
        let Some(spec) = registry.page(id) else {
            continue;
        };
        let Some(source) = store.read(&page_file(id))? else {
            continue;
        };
        // A file that read when it was saved and no longer does (a build
        // since moved the syntax) leaves the default drawn until an
        // administrator saves it again.
        if let Ok(rendered) = render_page(&source, spec) {
            pages.insert(
                id.clone(),
                json!({ "html": rendered.html, "at": saved.at, "by": saved.by }),
            );
        }
    }
    let style = meta.style.as_ref().map_or(Value::Null, |_| {
        Value::String(meta.style_version.to_string())
    });
    Ok(json!({ "pages": pages, "style": style }))
}

/// `GET /api/pages/{page}`: what the editor needs, for administrators.
///
/// # Errors
/// Why it was refused, or why the repository failed.
pub fn cmd_get(store: &mut dyn Store, id: &str) -> anyhow::Result<Value> {
    let registry = registry(store)?;
    known(&registry, id)?;
    let default = store.default_source(id)?.unwrap_or_default();
    let custom = store.read(&page_file(id))?;
    let base = store.read(&base_file(id))?;
    let default_changed = custom.is_some() && base.as_deref() != Some(default.as_str());
    let history = store.history(&page_file(id), HISTORY)?;
    Ok(json!({
        "id": id,
        "source": custom.clone().unwrap_or_else(|| default.clone()),
        "default": default,
        "custom": custom.is_some(),
        "defaultChanged": default_changed,
        "history": history,
    }))
}

/// `PUT /api/pages/{page}`: saves a page that reads with no problem.
///
/// # Errors
/// Why it was refused, or why the repository failed.
pub fn cmd_put(
    store: &mut dyn Store,
    id: &str,
    source: &str,
    author: &Author,
) -> anyhow::Result<Value> {
    let registry = registry(store)?;
    let spec = known(&registry, id)?;
    if source.len() > MAX_PAGE {
        return Err(Invalid(format!("the page is over {} KiB", MAX_PAGE / 1024)).into());
    }
    let rendered = render_page(source, spec).map_err(|e| Invalid(e.to_string()))?;
    if let Some(p) = rendered.problems.first() {
        return Err(Invalid(format!(
            "line {}, column {}: {}",
            p.place.line, p.place.column, p.message
        ))
        .into());
    }
    let default = store.default_source(id)?.unwrap_or_default();
    let mut meta = meta(store);
    let first = !meta.pages.contains_key(id);
    meta.pages.insert(
        id.to_string(),
        Saved {
            at: rfc3339(store.now()),
            by: author.login.clone(),
        },
    );
    let title = &spec.title;
    let message = if first {
        format!("Change the {title} page")
    } else {
        format!("Edit the {title} page")
    };
    store.commit(
        &[
            (page_file(id), Some(normalize(source))),
            (base_file(id), Some(default)),
            (META_FILE.to_string(), Some(meta_text(&meta))),
        ],
        author,
        &message,
    )?;
    cmd_list(store)
}

/// `DELETE /api/pages/{page}`: LosOS's default again. The page's history
/// stays in the repository.
///
/// # Errors
/// Why it was refused, or why the repository failed.
pub fn cmd_reset(store: &mut dyn Store, id: &str, author: &Author) -> anyhow::Result<Value> {
    let registry = registry(store)?;
    let title = &known(&registry, id)?.title;
    let mut meta = meta(store);
    if meta.pages.remove(id).is_some() || store.read(&page_file(id))?.is_some() {
        store.commit(
            &[
                (page_file(id), None),
                (base_file(id), None),
                (META_FILE.to_string(), Some(meta_text(&meta))),
            ],
            author,
            &format!("Put the {title} page back to LosOS's default"),
        )?;
    }
    cmd_list(store)
}

/// `GET /api/pages/style.css`: the administrators' stylesheet, if any.
///
/// # Errors
/// Why it was refused, or why the repository failed.
pub fn cmd_style(store: &mut dyn Store) -> anyhow::Result<Option<String>> {
    if meta(store).style.is_none() {
        return Ok(None);
    }
    store.read(STYLE_FILE)
}

/// `PUT /api/pages/style.css`.
///
/// # Errors
/// Why it was refused, or why the repository failed.
pub fn cmd_put_style(store: &mut dyn Store, css: &str, author: &Author) -> anyhow::Result<Value> {
    if css.len() > MAX_STYLE {
        return Err(Invalid(format!("the stylesheet is over {} KiB", MAX_STYLE / 1024)).into());
    }
    if css.contains('\0') {
        return Err(Invalid("the stylesheet holds a NUL character".into()).into());
    }
    if css.trim().is_empty() {
        return cmd_reset_style(store, author);
    }
    let mut meta = meta(store);
    let first = meta.style.is_none();
    meta.style = Some(Saved {
        at: rfc3339(store.now()),
        by: author.login.clone(),
    });
    meta.style_version += 1;
    store.commit(
        &[
            (STYLE_FILE.to_string(), Some(normalize(css))),
            (META_FILE.to_string(), Some(meta_text(&meta))),
        ],
        author,
        if first {
            "Add a stylesheet for the pages"
        } else {
            "Edit the pages' stylesheet"
        },
    )?;
    cmd_list(store)
}

/// `DELETE /api/pages/style.css`.
///
/// # Errors
/// Why it was refused, or why the repository failed.
pub fn cmd_reset_style(store: &mut dyn Store, author: &Author) -> anyhow::Result<Value> {
    let mut meta = meta(store);
    if meta.style.take().is_some() {
        meta.style_version += 1;
        store.commit(
            &[
                (STYLE_FILE.to_string(), None),
                (META_FILE.to_string(), Some(meta_text(&meta))),
            ],
            author,
            "Remove the pages' stylesheet",
        )?;
    }
    cmd_list(store)
}

/// Text as the repository keeps it: Unix line ends and a last one.
fn normalize(text: &str) -> String {
    let mut out = text.replace("\r\n", "\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn meta_text(meta: &Meta) -> String {
    let mut s = serde_json::to_string_pretty(meta).unwrap_or_else(|_| "{}".into());
    s.push('\n');
    s
}

/// What the repository says it is, written when it is made.
pub const README: &str = "# The pages of this LosOS box\n\n\
Each page of the admin UI and of the apps is an MDX file that places the page's blocks. \
LosOS ships a default for every page; a file here replaces it.\n\n\
- `<page>.mdx` is a page an administrator changed.\n\
- `defaults/<page>.mdx` is LosOS's default as it was when they saved, so a later change to the default shows.\n\
- `style.css` is their stylesheet, loaded after LosOS's own on every page. Each page names itself on the root element, `html[data-page=\"overview\"]`.\n\
- `pages.json` says who saved each and when.\n\n\
Change them in Settings, Look, Pages. Every save and reset is a commit here.\n";

/// Seconds since the epoch as RFC 3339, in UTC.
#[must_use]
pub fn rfc3339(secs: u64) -> String {
    let days = (secs / 86_400).cast_signed();
    let rest = secs % 86_400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests;
