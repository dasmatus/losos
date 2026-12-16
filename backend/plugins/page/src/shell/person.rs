//! The person at the foot of the sidebar and in the top bar: their avatar,
//! their menu (components/person-menu.tsx) and the card's backdrop.

use super::{
    href, menu, preference_rows, Frame, Person, BASE, MENU_ITEM, POPUP, POPUP_UP, SUMMARY,
};
use crate::html::{el, Html};
use crate::icons;
use crate::ui::icon;

impl Person {
    /// Behind the sidebar's card: the banner blurred, over their colour's
    /// wash, under a veil of the surface (components/person-menu.tsx's
    /// `CardBackdrop`). Gone on the narrow rail.
    #[must_use]
    pub fn card_backdrop(&self) -> Html {
        el("span")
            .attr("aria-hidden", "true")
            .attr("data-slot", "person-card-backdrop")
            .attr_opt("data-accent", self.accent.as_deref())
            .class("absolute inset-0 -z-10 bg-person-wash group-data-[collapsible=icon]/sidebar:hidden")
            .child(self.banner.as_deref().map(|src| {
                Html::from(
                    el("img")
                        .attr("src", src)
                        .attr("alt", "")
                        .attr("data-testid", "person-card-banner")
                        .class("absolute inset-0 size-full scale-125 object-cover blur-md"),
                )
            }))
            .child(el("span").class("absolute inset-0 bg-surface/60 transition-colors duration-150 group-hover/person:bg-surface/45 group-open/person:bg-surface/45"))
            .into()
    }
}

/// components/person.tsx's PersonAvatar at size xs.
#[must_use]
pub fn avatar(person: &Person) -> Html {
    let inner: Html = match (&person.picture, &person.initial) {
        (Some(src), _) => el("img")
            .attr("src", src)
            .attr("alt", "")
            .class("size-full object-cover")
            .into(),
        (None, Some(letter)) => el("span").attr("aria-hidden", "true").text(letter).into(),
        (None, None) => return icon(icons::USER_CIRCLE, 18, ""),
    };
    el("span")
        .attr("data-slot", "avatar")
        .attr_opt("data-accent", person.accent.as_deref())
        .class("relative inline-flex shrink-0 items-center justify-center overflow-hidden rounded-full bg-person-wash font-medium text-person select-none size-6 text-[10px]")
        .child(inner)
        .into()
}

/// components/person-menu.tsx; `full` is the sidebar foot's row, whose
/// menu opens upwards.
pub(crate) fn person_menu(f: &Frame<'_>, person: &Person, full: bool) -> Html {
    let m = f.m;
    menu("person")
        .class("group/person min-w-0 shrink")
        .when(full, |d| d.class("flex-1"))
        .child(
            el("summary")
                .attr("data-testid", "signed-in-as")
                .attr("aria-label", &format!("{}: {}", person.label, person.tip))
                .class(SUMMARY)
                .class("inline-flex min-w-0 cursor-pointer items-center gap-1.5 px-2 text-sm text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent")
                .when(!full, |s| s.class("h-[34px] rounded-control hover:bg-sunk group-open/person:bg-sunk"))
                // The full row is a card: the whole of it opens the menu, so
                // it has no arrow, and the banner sits blurred behind it.
                .when(full, |s| s.class("relative isolate w-full overflow-hidden rounded-card border border-line/70 py-2 group-data-[collapsible=icon]/sidebar:size-9 group-data-[collapsible=icon]/sidebar:justify-center group-data-[collapsible=icon]/sidebar:border-0 group-data-[collapsible=icon]/sidebar:px-0").child(person.card_backdrop()))
                .child(avatar(person))
                .child(if full {
                    el("span")
                        .class("flex min-w-0 flex-1 flex-col text-left group-data-[collapsible=icon]/sidebar:hidden")
                        .child(
                            el("span")
                                .attr("data-testid", "signed-in-name")
                                .class("truncate text-[13px] leading-tight font-medium")
                                .text(&person.label),
                        )
                        .child(person.subtitle.as_deref().map(|s| {
                            Html::from(el("span").class("truncate text-[11.5px] leading-tight text-muted").text(s))
                        }))
                } else {
                    el("span")
                        .attr("data-testid", "signed-in-name")
                        .class("hidden max-w-[12rem] truncate sm:inline")
                        .text(&person.label)
                })
                .when(!full, |s| {
                    s.child(icon(
                        icons::ARROW_DOWN_01,
                        14,
                        "text-faint transition-[rotate] duration-150 ease-snap group-open/person:rotate-180 max-sm:hidden",
                    ))
                }),
        )
        .child(
            el("div")
                .attr("role", "menu")
                .attr("data-slot", "person-menu")
                .class(if full { POPUP_UP } else { POPUP })
                .class(if full { "left-0 w-64 max-w-[calc(100vw-2rem)]" } else { "right-0 w-64 max-w-[calc(100vw-2rem)]" })
                .child(
                    el("div")
                        .class("flex flex-col gap-0.5 px-2 pt-1.5 pb-2")
                        .child(el("span").class("truncate text-[13.5px] font-medium").text(&person.label))
                        .child(el("span").class("text-[12px] leading-snug text-muted").text(&person.tip)),
                )
                .child(el("div").attr("role", "separator").class("my-1 h-px bg-hair"))
                .children(preference_rows(f))
                .child(el("div").attr("role", "separator").class("my-1 h-px bg-hair"))
                .when(person.account, |d| {
                    d.child(
                        el("a")
                            .attr("role", "menuitem")
                            .attr("href", &href("/settings/account"))
                            .class(MENU_ITEM)
                            .child(icon(icons::USER_CIRCLE, 14, ""))
                            .child(el("span").class("flex-1").text(&m.t("settings.panes.account.label"))),
                    )
                })
                .child(
                    el("form")
                        .attr("method", "post")
                        .attr("action", &format!("{BASE}/sign-out"))
                        .child(
                            el("button")
                                .attr("type", "submit")
                                .attr("role", "menuitem")
                                .attr("data-testid", "sign-out")
                                .class(MENU_ITEM)
                                .child(icon(icons::LOGOUT_01, 14, ""))
                                .child(el("span").class("flex-1 text-left").text(&m.t("shell.signOut"))),
                        ),
                ),
        )
        .into()
}
