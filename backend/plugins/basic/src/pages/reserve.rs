//! The Storage pane's reserve: the space held back, and the dialog that
//! asks before it is used.

use crate::format;
use losos_page::html::{el, Html};
use losos_page::i18n::{Messages, Var};
use losos_page::ui::{self, Size, Variant};

/// The reserve the box reported, in bytes: `None` when it did not say.
#[derive(losos_fields::Fields)]
#[fields(names(bytes), get, new)]
pub(super) struct Reserve(Option<u64>);

impl Reserve {
    /// Some space is still held back.
    pub(super) fn has(&self) -> bool {
        self.0.is_some_and(|r| r > 0)
    }

    /// The reserve was used already.
    pub(super) fn spent(&self) -> bool {
        self.0 == Some(0)
    }

    /// The button that opens the dialog, or a disabled one when there is
    /// nothing held back or a rebuild runs.
    pub(super) fn action(&self, messages: &Messages, busy: bool) -> Html {
        let m = messages;
        if !self.has() || busy {
            ui::button(Variant::Secondary, Size::Sm)
                .attr("type", "button")
                .flag("disabled", true)
                .text(&m.t(if self.spent() {
                    "panes.storage.reserveUsed"
                } else {
                    "panes.storage.useReserve"
                }))
                .into()
        } else {
            Html::from(
                el("label")
                    .attr("for", "basic-grow")
                    .attr("role", "button")
                    .class(&ui::button_classes(Variant::Secondary, Size::Sm))
                    .class("cursor-pointer")
                    .text(&m.t("panes.storage.useReserve")),
            )
        }
    }

    /// The dialog that asks before the reserve is used, opened by its
    /// checkbox, pushed onto `body`.
    pub(super) fn dialog(&self, messages: &Messages, here: &str, body: &mut Html) {
        let m = messages;
        let text = format!(
            "{} {}",
            m.tv(
                "panes.storage.dialogAdds",
                &[("size", Var::Text(format::bytes_1024(m.locale(), self.0)))]
            ),
            m.t("panes.storage.dialogTail")
        );
        let dialog = el("form")
            .attr("method", "post")
            .attr("action", here)
            .child(ui::hidden("grow", "1"))
            .child(ui::dialog_header(
                "basic-grow-title",
                &m.t("panes.storage.dialogTitle"),
                &text,
            ))
            .child(
                ui::dialog_footer()
                    .child(
                        el("label")
                            .attr("for", "basic-grow")
                            .attr("role", "button")
                            .class(&ui::button_classes(Variant::Ghost, Size::Md))
                            .class("cursor-pointer")
                            .text(&m.t("panes.storage.cancel")),
                    )
                    .child(
                        ui::button(Variant::Primary, Size::Md).text(&m.t("panes.storage.useIt")),
                    ),
            );
        body.push(
            el("input")
                .attr("type", "checkbox")
                .id("basic-grow")
                .attr("data-basic-toggle", "")
                .attr("aria-hidden", "true")
                .attr("tabindex", "-1")
                .class("sr-only"),
        );
        body.push(ui::dialog(
            "w-[min(28rem,calc(100vw-2rem))]",
            "basic-grow-title",
            dialog,
        ));
    }
}
