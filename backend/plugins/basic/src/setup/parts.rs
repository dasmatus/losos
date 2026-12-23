//! The pieces every step is made of (screens/wizard/parts.tsx,
//! TrustCommand.tsx's line and Wizard.tsx's two buttons).

use super::progress::Step;
use losos_page::html::{el, El, Html};
use losos_page::i18n::Messages;
use losos_page::icons;
use losos_page::ui::{self, Size, Variant};

pub(crate) struct Parts;

impl Parts {
    /// A step's title and the sentence under it.
    pub(crate) fn head(title: &str, lead: Option<&str>) -> Html {
        el("header")
            .child(el("h1").class("wizard-title").text(title))
            .child(lead.map(|lead| Html::from(el("p").class("wizard-lead").text(lead))))
            .into()
    }

    pub(crate) fn text(words: impl Into<Html>) -> El {
        el("p")
            .class("text-[16px] leading-relaxed text-ink")
            .child(words)
    }

    /// The step's row of buttons.
    pub(crate) fn actions() -> El {
        el("div").class("wizard-actions flex flex-wrap items-center gap-2.5")
    }

    pub(crate) fn back(messages: &Messages, to: Step) -> Html {
        ui::link_button(&to.href(), Variant::Outline, Size::Lg)
            .class("mr-auto")
            .child(ui::icon(icons::ARROW_LEFT_01, 18, ""))
            .text(&messages.t("wizard.nav.back"))
            .into()
    }

    pub(crate) fn forward(messages: &Messages, to: Step) -> Html {
        ui::link_button(&to.href(), Variant::Primary, Size::Lg)
            .text(&messages.t("wizard.nav.continue"))
            .child(ui::icon(icons::ARROW_RIGHT_01, 18, ""))
            .into()
    }

    /// A label above a value.
    pub(crate) fn readout(label: &str, value: impl Into<Html>) -> El {
        el("div")
            .class("flex flex-col gap-1")
            .child(
                el("span")
                    .class("text-[15px] font-semibold text-ink")
                    .text(label),
            )
            .child(value)
    }

    /// A value to read or select, one click for all of it.
    pub(crate) fn value(size: &str, text: &str) -> Html {
        el("code")
            .class("numeric text-ink select-all")
            .class(size)
            .text(text)
            .into()
    }

    /// The dark strip with a line in it, which one click selects whole.
    pub(crate) fn strip(size: &str, line: &str) -> El {
        el("div")
            .attr("data-slot", "code-block")
            .attr("data-variant", "default")
            .attr("data-size", size)
            .class("group/code-block relative flex w-full min-w-0 flex-col overflow-hidden rounded-card text-sm has-[>[data-slot=code-block-content]:focus-visible]:ring-2 has-[>[data-slot=code-block-content]:focus-visible]:ring-accent/30 data-[size=sm]:text-xs bg-sunk text-ink ring-1 ring-line")
            .child(
                el("pre")
                    .attr("data-slot", "code-block-content")
                    .attr("data-wrap", "true")
                    .attr("dir", "ltr")
                    .attr("tabindex", "0")
                    .class("min-h-0 min-w-0 overflow-auto px-4 py-4 text-start font-mono leading-relaxed outline-none group-data-[size=sm]/code-block:px-3 group-data-[size=sm]/code-block:py-3 data-wrap:wrap-break-word data-wrap:whitespace-pre-wrap select-all")
                    .child(
                        el("code")
                            .attr("data-slot", "code-block-code")
                            .class("grid min-h-[1lh] min-w-max content-start in-data-wrap:min-w-0")
                            .text(line),
                    ),
            )
    }

    /// The script page's button for what only a script can do (copy, print),
    /// which here opens the keys that do it.
    pub(crate) fn tell(glyph: &str, label: &str, keys: &str) -> Html {
        el("details")
            .attr("data-basic-menu", "tell")
            .class("wizard-tell relative flex")
            .child(
                el("summary")
                    .attr("data-slot", "button")
                    .class("list-none [&::-webkit-details-marker]:hidden cursor-pointer w-full")
                    .class(&ui::button_classes(Variant::Outline, Size::Lg))
                    .child(ui::icon(glyph, 18, ""))
                    .text(label),
            )
            .child(
                el("p")
                    .attr("data-slot", "basic-popup")
                    .attr("role", "status")
                    .class("wizard-keys z-50 rounded-card border border-line bg-surface px-3.5 py-2.5 text-[15px] leading-snug text-ink shadow-pop")
                    .text(keys),
            )
            .into()
    }

    /// A link to the handbook, as components/ui/help-link.tsx draws it.
    pub(crate) fn help(page: &str, label: &str) -> Html {
        el("a")
            .attr("href", &format!("/handbook/{page}/"))
            .attr("target", "_blank")
            .attr("rel", "noopener")
            .class("inline-flex items-center gap-1 text-[12.5px] font-medium text-accent underline-offset-2 hover:underline")
            .child(ui::icon(icons::BOOK_OPEN_01, 14, ""))
            .text(label)
            .into()
    }
}
