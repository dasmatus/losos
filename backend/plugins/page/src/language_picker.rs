//! components/ui/language-picker.tsx without a script: the same box, a
//! disclosure whose choices are buttons of one form that changes the page's
//! cookie and comes back.

use crate::html::{el, Html};
use crate::i18n::Locale;
use crate::icons;
use crate::shell::{choice, menu, prefs_form, Frame, POPUP_UP, SUMMARY};
use crate::ui::icon;
use alloc::{string::ToString, vec};

/// The picker for a page with no top bar, its choices opening upwards.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct LanguagePicker<'a> {
    frame: &'a Frame<'a>,
    class: &'a str,
}

impl LanguagePicker<'_> {
    #[must_use]
    pub fn draw(&self) -> Html {
        let (messages, picked) = (self.frame.m(), self.frame.prefs().lang());
        let label = messages.t("ui.language.label");
        let auto = messages.t("ui.language.auto");
        let now = picked.map_or_else(|| auto.clone(), |locale| locale.own_name().to_string());
        let mut choices = vec![choice("lang", "auto", &auto, None, None, picked.is_none())];
        choices.extend(Locale::all().into_iter().map(|locale| {
            let code = locale.code();
            let on = picked == Some(locale);
            choice("lang", code, locale.own_name(), None, Some(code), on)
        }));
        menu("language")
            .class("inline-flex")
            .class(self.class)
            .child(
                el("summary")
                    .attr("title", &label)
                    .attr("data-testid", "language-picker")
                    .class(SUMMARY)
                    .class("inline-flex h-full cursor-pointer items-center gap-1.5 rounded-control border border-line pr-2 pl-2 text-[15px] text-faint hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none max-sm:min-w-11 max-sm:justify-center")
                    .child(icon(icons::LANGUAGE_CIRCLE, 16, ""))
                    .child(el("span").class("sr-only").text(&label))
                    .child(el("span").class("text-ink max-sm:sr-only").text(&now)),
            )
            .child(
                prefs_form(self.frame)
                    .attr("role", "menu")
                    .attr("aria-label", &label)
                    .attr("data-slot", "basic-popup")
                    .class(POPUP_UP)
                    .class("left-0 w-56")
                    .children(choices),
            )
            .into()
    }
}
