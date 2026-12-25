//! The word a change of the Store leaves for the page it goes back to,
//! and the confirmation that page makes of it.

use crate::host::Answer;
use crate::{encode, web};
use alloc::{format, string::String};
use losos_page::i18n::{Messages, Var};
use losos_page::ui::Toast;

/// What a form of the Store changed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flash {
    Install,
    Remove,
    Share,
    Unshare,
}

impl Flash {
    fn every() -> [Self; 4] {
        [Self::Install, Self::Remove, Self::Share, Self::Unshare]
    }

    fn id(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Remove => "remove",
            Self::Share => "share",
            Self::Unshare => "unshare",
        }
    }

    /// The sentences for a change that worked and one that did not.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Install => ("store.installedToast", "store.installFailed"),
            Self::Remove => ("store.removed", "store.removeFailed"),
            Self::Share => ("storeSharing.created.title", "store.failed"),
            Self::Unshare => ("storeSharing.revoked", "storeSharing.revokeFailed"),
        }
    }

    /// The word for `answer`: what was changed and, when it failed, why.
    pub(super) fn word(self, answer: &Answer, name: &str) -> String {
        let (how, why) = if answer.ok() {
            ("done", "")
        } else {
            (
                "failed",
                answer.json()["error"].as_str().unwrap_or_default(),
            )
        };
        let (id, name, why) = (self.id(), encode(name), encode(why));
        format!("store-{id}.{how}.{name}.{why}")
    }

    /// The toast a word of these stands for.
    pub(crate) fn toast(messages: &Messages, word: &str) -> Option<Toast> {
        let mut parts = word.strip_prefix("store-")?.splitn(4, '.');
        let what = parts.next()?;
        let done = parts.next()? == "done";
        let name = web::decode(parts.next()?);
        let why = web::decode(parts.next()?);
        let change = Self::every().into_iter().find(|flash| flash.id() == what)?;
        let (worked, failed) = change.words();
        Some(
            Toast::build()
                .tone(if done { "success" } else { "error" })
                .title(messages.tv(
                    if done { worked } else { failed },
                    &[("name", Var::Text(name))],
                ))
                .body(why)
                .done(),
        )
    }
}
