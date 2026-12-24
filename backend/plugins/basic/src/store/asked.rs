//! What an address of the Store asks for: the page, and the dialog over it.

use crate::web;
use alloc::format;
use alloc::string::{String, ToString};
use losos_page::store_view::StoreView;
use losos_plugin::Request;

/// The query of `/basic/apps`, read.
pub(crate) struct Asked {
    pub(crate) view: StoreView,
    /// The catalogue entry whose install dialog is open.
    pub(super) install: Option<String>,
    /// The app whose removal is to be confirmed.
    pub(super) remove: Option<String>,
    /// The dialog that shares a config.
    pub(super) share: bool,
    /// The share to show: what was pasted, or empty to ask for it.
    pub(super) open: Option<String>,
    /// Read the sources that failed once more.
    pub(crate) again: bool,
    /// Where the browser reached the box, for a share's whole address.
    pub(super) origin: String,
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
            origin: format!("{}://{}", from.proto, from.host),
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
mod tests {
    use super::*;

    fn token(open: &str) -> Option<String> {
        Asked {
            view: StoreView::Sharing,
            install: None,
            remove: None,
            share: false,
            open: Some(open.to_string()),
            again: false,
            origin: String::new(),
        }
        .token()
    }

    #[test]
    fn a_token_is_read_out_of_what_was_pasted() {
        assert_eq!(token(" abc-1 ").as_deref(), Some("abc-1"));
        assert_eq!(
            token("https://box.local/api/store/share/abc-1?x=1").as_deref(),
            Some("abc-1")
        );
        assert_eq!(token("/share/abc.2/").as_deref(), Some("abc.2"));
        assert_eq!(token("not a token"), None);
        assert_eq!(token(""), None);
    }
}
