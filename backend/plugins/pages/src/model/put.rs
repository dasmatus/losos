//! Saving a page.

use super::errors::{Author, Invalid};
use super::{
    base_file, cmd_list, known, meta, meta_text, normalize, page_file, registry, rfc3339, Saved,
    Store, MAX_PAGE, META_FILE,
};
use alloc::format;
use alloc::string::ToString;
use serde_json::Value;

/// Saving a page.
pub struct Put;

impl Put {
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
            return Err(Invalid::new(format!("the page is over {} KiB", MAX_PAGE / 1024)).into());
        }
        let rendered = spec
            .render(source)
            .map_err(|e| Invalid::new(e.to_string()))?;
        if let Some(p) = rendered.problems.first() {
            return Err(Invalid::new(format!(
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
                by: author.login().clone(),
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
}
