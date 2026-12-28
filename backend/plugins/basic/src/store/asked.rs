//! What an address of the Store asks for: the page, and the dialog over it.

use crate::web;
use alloc::format;
use alloc::string::{String, ToString};
use losos_page::store_view::StoreView;
use losos_plugin::Request;

/// The query of `/basic/apps`, read.
#[derive(losos_fields::Fields)]
#[fields(get(install, remove, share, open, again, origin), copy(view))]
pub(crate) struct Asked {
    view: StoreView,
    /// The catalogue entry whose install dialog is open.
    install: Option<String>,
    /// The app whose removal is to be confirmed.
    remove: Option<String>,
    /// The dialog that shares a config.
    share: bool,
    /// The share to show: what was pasted, or empty to ask for it.
    open: Option<String>,
    /// Read the sources that failed once more.
    again: bool,
    /// Where the browser reached the box, for a share's whole address.
    origin: String,
}

impl Asked {
    pub(crate) fn of(req: &Request, admin: bool) -> Self {
        let from = web::forwarded(req);
        Self {
            view: StoreView::asked(web::query(req, "view").as_deref(), admin),
            install: web::query(req, "install").filter(|id| !id.is_empty()),
            remove: web::query(req, "remove").filter(|release| !release.is_empty()),
            share: web::query(req, "share").is_some(),
            open: web::query(req, "open"),
            again: web::query(req, "again").is_some(),
            origin: format!("{}://{}", from.proto(), from.host()),
        }
    }

    /// Whether a dialog is open.
    pub(super) fn asks(&self) -> bool {
        self.install.is_some() || self.remove.is_some() || self.share || self.open.is_some()
    }

    /// The token in what somebody pasted: a share's address or the token.
    pub(super) fn token(&self) -> Option<String> {
        let text = self.open.as_deref()?.trim();
        let last = text
            .rsplit_once("/share/")
            .map_or(text, |(_, token)| token)
            .split(['?', '#', '/'])
            .next()?;
        let sound = (1..=200).contains(&last.len())
            && last
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._~-".contains(&byte));
        sound.then(|| last.to_string())
    }
}

#[cfg(test)]
mod tests;
