//! What sits behind the pages: the background, what it is before anyone
//! picks one, and the document a person's is kept in.

use alloc::string::{String, ToString};
use serde::{Deserialize, Serialize};

use super::{default_veil, Look, DEFAULT_VEIL};

/// What sits behind the admin page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Background {
    /// The theme's plain ground colour.
    None,
    /// One of [`super::SHIPPED`].
    Shipped { name: String },
    /// A picture the owner uploaded, kept beside the document.
    Upload {
        /// Bumped on every upload; the page puts it in the URL.
        version: u64,
        #[serde(rename = "contentType")]
        content_type: String,
    },
}

/// The moving pixels, until someone picks something else.
impl Default for Background {
    fn default() -> Self {
        Background::Shipped {
            name: "pixels".to_string(),
        }
    }
}

/// One person's background, at `$LOSOS_STATE_DIR/looks/<name>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set, take(background))]
pub struct Mine {
    #[serde(default)]
    background: Background,
    /// Whether somebody picked `background`. A plain one without this was
    /// written while plain was the default.
    #[serde(default)]
    chosen: bool,
    #[serde(default = "default_veil")]
    veil: u8,
}

impl Default for Mine {
    fn default() -> Self {
        Mine {
            background: Background::default(),
            chosen: false,
            veil: DEFAULT_VEIL,
        }
    }
}

impl Mine {
    /// The box's own background, out of its document.
    #[must_use]
    pub fn of_box(look: Look) -> Mine {
        Mine {
            background: look.background,
            chosen: look.chosen,
            veil: look.veil,
        }
        .settled()
    }

    /// The default in place of a plain background nobody picked: saving a
    /// widget wrote one into the box's document, and the owner's first look
    /// copied it.
    #[must_use]
    pub fn settled(mut self) -> Mine {
        if !self.chosen && self.background == Background::None {
            self.background = Background::default();
        }
        self
    }
}
