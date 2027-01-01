//! The `losos.*` option tree as a document (`nix/options-doc.nix`), and the
//! gate it puts on an Apply. The admin UI draws the Advanced pane from the
//! same document, so a key the pane could not draw is one the gate refuses.

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

mod alias;
mod editor;
mod gate;
mod join;
mod literal;
mod managed;
mod requires;

pub use alias::Alias;
pub use editor::Editor;
pub use gate::Rejected;
pub use literal::Literal;
pub use managed::Keeper;

/// One declared option.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(
        name,
        editor,
        nix_type,
        description,
        default,
        default_text,
        current,
        fixed
    ),
    copy(hidden)
)]
#[serde(rename_all = "camelCase")]
pub struct OptionDoc {
    /// Dotted, without the `losos.` prefix: `cluster.enable`.
    name: String,
    /// The first path segment, or `general` for a top-level option.
    group: String,
    /// How the pane edits it, and what fits it.
    editor: Editor,
    /// Its Nix type in words.
    nix_type: String,
    /// What the declaration says about it.
    #[serde(default)]
    description: String,
    /// The value it has when nobody sets it.
    #[serde(default)]
    default: Value,
    /// The default as the declaration spells it.
    #[serde(default)]
    default_text: Option<String>,
    /// What the last rebuild merged, from the configuration the document was
    /// built against.
    #[serde(default)]
    current: Value,
    /// The pane asks before changing one of these.
    #[serde(default)]
    danger: bool,
    /// Who sets the value at normal priority, when someone does: a line in
    /// `overrides.nix` would collide with it.
    #[serde(default)]
    fixed: Option<String>,
    /// Set by the installer or the flake, never by an Apply.
    #[serde(default)]
    read_only: bool,
    /// Declared `visible = false`: the pane does not draw it, the gate still
    /// takes it.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    hidden: bool,
    /// The option this one takes effect under (`sharingMyStorage` for
    /// `vms.host`): while that is off or empty, the pane shows this one as
    /// unavailable and says why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    needs: Option<String>,
    /// The option this one does not build without.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    requires: Option<String>,
    /// Whether the gateway the box joined sets it.
    #[serde(flatten)]
    keeper: Keeper,
}

/// The whole document.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(options))]
pub struct OptionsDoc {
    /// The shape of the document, [`OptionsDoc::known_version`].
    version: u64,
    /// Every option the box declares.
    options: Vec<OptionDoc>,
    /// Prefixes left out, with the reason each was.
    #[serde(default)]
    excluded: Map<String, Value>,
}

impl OptionsDoc {
    /// The document version this build reads; `nix/options-doc.nix` stamps
    /// it.
    #[must_use]
    pub fn known_version() -> u64 {
        1
    }

    /// Read the document as `modules/config-repo.nix` wrote it.
    ///
    /// # Errors
    /// On another version, rather than a guess: a newer document could carry
    /// an editor the gate would misread as "anything goes".
    pub fn parse(text: &str) -> anyhow::Result<OptionsDoc> {
        let doc: OptionsDoc = serde_json::from_str(text).map_err(anyhow::Error::new)?;
        let known = Self::known_version();
        if doc.version != known {
            anyhow::bail!(
                "options document is version {}, this lososd reads version {known}",
                doc.version
            );
        }
        Ok(doc)
    }

    /// The option called `name`, by its name of today.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&OptionDoc> {
        self.options.iter().find(|option| option.name == name)
    }
}

#[cfg(test)]
mod tests;
