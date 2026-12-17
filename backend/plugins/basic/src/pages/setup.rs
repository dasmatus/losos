//! AppGrid.tsx's `SetupPrompt`, on the Overview while LosOS Cloud is not
//! set up yet, and in the card of apps.

use losos_page::html::{el, Html};
use losos_page::i18n::Messages;
use losos_page::icons;
use losos_page::shell;
use losos_page::ui::{self, Size, Variant};

/// The prompt to finish setting the box up.
pub struct SetupPrompt;

impl SetupPrompt {
    /// The prompt. The first-run wizard is a script page, so this one says
    /// so on the page it opens.
    #[must_use]
    pub fn draw(messages: &Messages) -> Html {
        let m = messages;
        el("div")
            .class("flex flex-col items-start gap-3 rounded-card border border-dashed border-line bg-sunk/60 px-4 py-4 sm:flex-row sm:items-center sm:gap-4 animate-rise [animation-delay:70ms]")
            .child(
                el("span")
                    .class("flex size-10 shrink-0 items-center justify-center rounded-card bg-accent-wash text-accent")
                    .child(ui::icon(icons::ROCKET_01, 21, "")),
            )
            .child(
                el("div")
                    .class("min-w-0 flex-1")
                    .child(ui::hint(
                        el("p").class("text-[13.5px] font-medium text-ink").text(&m.t("home.setup.title")),
                        &m.t("home.setup.body"),
                        "home-setup-hint",
                    )),
            )
            .child(
                ui::link_button(&shell::href("/setup"), Variant::Primary, Size::Sm)
                    .class("shrink-0 no-underline")
                    .text(&m.t("home.setup.action")),
            )
            .into()
    }

    /// The Overview's Setup block: the prompt across the grid, or nothing
    /// once LosOS Cloud has files.
    #[must_use]
    pub fn block(messages: &Messages, files: bool) -> Html {
        if files {
            return Html::new();
        }
        el("div")
            .class("lg:col-span-2")
            .child(Self::draw(messages))
            .into()
    }
}
