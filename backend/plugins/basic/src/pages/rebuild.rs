//! The bar that shows a rebuild.

use super::{Rebuild, BAR};
use crate::settings::Watch;
use losos_page::html::{el, Html};
use losos_page::i18n::Messages;
use losos_page::ui;
use losos_page::ui::Toast;

impl Rebuild {
    #[must_use]
    pub fn busy(&self) -> bool {
        matches!(self.watch, Watch::Building { .. } | Watch::Starting)
    }

    /// The toast of a rebuild of ours that ended.
    #[must_use]
    pub fn toast(&self, words: &Messages) -> Option<Toast> {
        match &self.watch {
            Watch::Ended {
                done: true,
                message,
            } => Some(
                Toast::build()
                    .tone("success")
                    .title(words.t("settings.form.doneTitle"))
                    .body(if message.is_empty() {
                        words.t("settings.form.doneMessage")
                    } else {
                        message.clone()
                    })
                    .done(),
            ),
            Watch::Ended {
                done: false,
                message,
            } => Some(
                Toast::build()
                    .tone("error")
                    .title(words.t("settings.form.failedTitle"))
                    .body(if message.is_empty() {
                        words.t("settings.form.failedMessage")
                    } else {
                        message.clone()
                    })
                    .done(),
            ),
            _ => None,
        }
    }
}

/// The bar that shows a rebuild.
pub(super) struct RebuildBar;

impl RebuildBar {
    /// apply-bar.tsx while a rebuild runs: the spinner, the sweeping band and
    /// lososd's last line. The page asks again every few seconds.
    pub(super) fn rebuild_bar(words: &Messages, watch: &Watch) -> Html {
        let (title, message) = match watch {
            Watch::Building {
                ours: true,
                message,
            } => (words.t("settings.form.applyingYours"), message.clone()),
            Watch::Building {
                ours: false,
                message,
            } => (words.t("settings.form.joinedTitle"), message.clone()),
            _ => (
                words.t("settings.form.applyingYours"),
                words.t("settings.form.starting"),
            ),
        };
        el("div")
            .attr("data-basic-rebuild", "")
            .class(BAR)
            .class("animate-rise flex-col items-stretch gap-2.5")
            .child(
                el("div")
                    .class("flex items-center gap-2.5")
                    .child(ui::Spinner::spinner(
                        16,
                        &words.t("settings.applyBar.spinner"),
                        "text-accent",
                    ))
                    .child(
                        el("p")
                            .class("flex-1 text-[13.5px] font-medium")
                            .text(&title),
                    ),
            )
            .child(ui::progress_sweep(
                &words.t("settings.form.applyingYours"),
                "",
            ))
            .child((!message.is_empty()).then(|| ui::log_view(&message)))
            .into()
    }
}
