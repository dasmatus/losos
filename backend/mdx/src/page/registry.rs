//! `blocks.json`: every page, the blocks it has and the props they take.

use super::{block_name_ok, page_id_ok};
use crate::components;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a block's prop may hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum BlockProp {
    /// Any text, up to 500 characters.
    Text,
    /// One of these words.
    Choice { values: Vec<String> },
    /// A whole number from 1 to 1000.
    Number,
    /// Present or not.
    Flag,
    /// A link: http, https, mailto or a path.
    Url,
}

impl BlockProp {
    pub(super) fn accepts(&self, value: &str) -> Result<(), String> {
        match self {
            BlockProp::Text => {
                if value.chars().count() <= 500 {
                    Ok(())
                } else {
                    Err("at most 500 characters".to_string())
                }
            }
            BlockProp::Choice { values } => {
                if values.iter().any(|v| v == value) {
                    Ok(())
                } else {
                    Err(format!("one of {}", values.join(", ")))
                }
            }
            BlockProp::Number => {
                if components::Prop::Number.accepts(value) {
                    Ok(())
                } else {
                    Err("a whole number from 1 to 1000".to_string())
                }
            }
            BlockProp::Flag => Err("written without a value".to_string()),
            BlockProp::Url => {
                let v = value.trim();
                let scheme = v
                    .split_once(':')
                    .filter(|(s, _)| {
                        !s.is_empty()
                            && s.bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
                    })
                    .map(|(s, _)| s.to_ascii_lowercase());
                match scheme.as_deref() {
                    None | Some("http" | "https" | "mailto") if v.len() <= 2048 => Ok(()),
                    None | Some("http" | "https" | "mailto") => {
                        Err("a link of at most 2048 characters".to_string())
                    }
                    Some(_) => Err("a link: http, https, mailto or a path".to_string()),
                }
            }
        }
    }
}

/// A prop of a block, as `blocks.json` gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropSpec {
    #[serde(flatten)]
    pub kind: BlockProp,
    /// Without it the block is not drawn.
    #[serde(default)]
    pub required: bool,
    /// What it does, for the editor.
    #[serde(default)]
    pub about: String,
}

/// One block a page has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockSpec {
    /// What it shows, for the editor.
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub props: BTreeMap<String, PropSpec>,
    /// Whether it takes MDX inside it (`<Section>…</Section>`).
    #[serde(default)]
    pub children: bool,
}

/// One page, as `blocks.json` gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageSpec {
    /// Its name in the editor's list.
    pub title: String,
    /// Where it opens, for the editor's link.
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub blocks: BTreeMap<String, BlockSpec>,
}

/// `blocks.json`: every page and its blocks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registry {
    pub pages: BTreeMap<String, PageSpec>,
}

impl Registry {
    /// Reads `blocks.json`.
    ///
    /// # Errors
    /// A page or block name that is not plain, or a block named like one
    /// of the document components.
    pub fn from_json(json: &str) -> Result<Registry, String> {
        #[derive(Deserialize)]
        struct File {
            pages: BTreeMap<String, PageSpec>,
        }
        let file: File = serde_json::from_str(json).map_err(|e| e.to_string())?;
        for (id, page) in &file.pages {
            if !page_id_ok(id) {
                return Err(format!("{id:?} is not a page name"));
            }
            for name in page.blocks.keys() {
                if !block_name_ok(name) {
                    return Err(format!("{id}: {name:?} is not a block name"));
                }
                if components::find(name).is_some() {
                    return Err(format!("{id}: {name} is the name of a document component"));
                }
            }
        }
        Ok(Registry { pages: file.pages })
    }

    #[must_use]
    pub fn page(&self, id: &str) -> Option<&PageSpec> {
        self.pages.get(id)
    }
}
