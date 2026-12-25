//! The menu under the signed-in person in the no-JS frame, as
//! components/person-menu.tsx draws it: who they are, the appearance and
//! language rows, Your account, Take the tour and Sign out. A `<details>`
//! like every menu of the frame (shell.rs).

use crate::html::{el, Html};
use crate::icons;
use crate::shell::{
    href, menu, preference_rows, Frame, Person, BASE, MENU_ITEM, POPUP, POPUP_UP, SUMMARY,
};
use crate::ui::icon;
use alloc::format;

impl Person {
    /// components/person.tsx's `PersonAvatar` at size xs.
    #[must_use]
    pub fn avatar(&self) -> Html {
        let inner: Html = match (self.picture(), self.initial()) {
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
            .attr_opt("data-accent", self.accent().as_deref())
            .class("relative inline-flex shrink-0 items-center justify-center overflow-hidden rounded-full bg-person-wash font-medium text-person select-none size-6 text-[10px]")
            .child(inner)
            .into()
    }
}

/// The menu for one person on one page. `full` is the sidebar foot's row,
/// whose menu opens upwards; otherwise the bar's compact trigger.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct PersonMenu<'a> {
    frame: &'a Frame<'a>,
    person: &'a Person,
    full: bool,
}

impl PersonMenu<'_> {
    /// The trigger with their picture and name, and the menu it opens.
    #[must_use]
    pub fn render(&self) -> Html {
        let (person, full) = (self.person, self.full);
        menu("person")
            .class("group/person min-w-0 shrink")
            .when(full, |d| d.class("flex-1"))
            .child(self.trigger())
            .child(
                el("div")
                    .attr("role", "menu")
                    .attr("data-slot", "person-menu")
                    .class(if full { POPUP_UP } else { POPUP })
                    .class(if full {
                        "left-0 w-64 max-w-[calc(100vw-2rem)]"
                    } else {
                        "right-0 w-64 max-w-[calc(100vw-2rem)]"
                    })
                    .child(
                        el("div")
                            .class("flex flex-col gap-0.5 px-2 pt-1.5 pb-2")
                            .child(
                                el("span")
                                    .class("truncate text-[13.5px] font-medium")
                                    .text(person.label()),
                            )
                            .child(
                                el("span")
                                    .class("text-[12px] leading-snug text-muted")
                                    .text(person.tip()),
                            ),
                    )
                    .child(
                        el("div")
                            .attr("role", "separator")
                            .class("my-1 h-px bg-hair"),
                    )
                    .children(preference_rows(self.frame))
                    .child(
                        el("div")
                            .attr("role", "separator")
                            .class("my-1 h-px bg-hair"),
                    )
                    .when(person.account(), |d| {
                        d.child(self.link(
                            "/settings/account",
                            icons::USER_CIRCLE,
                            "settings.panes.account.label",
                        ))
                    })
                    .child(self.link("/tour", icons::COMPASS_01, "tour.menu.take"))
                    .child(self.sign_out()),
            )
            .into()
    }

    /// The `<summary>`: their picture and name; in the sidebar a card with
    /// the second line and the banner, elsewhere with the arrow.
    fn trigger(&self) -> Html {
        let (person, full) = (self.person, self.full);
        el("summary")
            .attr("data-testid", "signed-in-as")
            .attr("aria-label", &format!("{}: {}", person.label(), person.tip()))
            .class(SUMMARY)
            .class("inline-flex min-w-0 cursor-pointer items-center gap-1.5 px-2 text-sm text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent")
            .when(!full, |s| s.class("h-[34px] rounded-control hover:bg-sunk group-open/person:bg-sunk"))
            // The full row is a card: the whole of it opens the menu, so it
            // has no arrow, and the banner sits blurred behind it.
            .when(full, |s| s.class("relative isolate w-full overflow-hidden rounded-card border border-line/70 py-2 group-data-[collapsible=icon]/sidebar:size-9 group-data-[collapsible=icon]/sidebar:justify-center group-data-[collapsible=icon]/sidebar:border-0 group-data-[collapsible=icon]/sidebar:px-0").child(person.card_backdrop()))
            .child(person.avatar())
            .child(if full {
                el("span")
                    .class("flex min-w-0 flex-1 flex-col text-left group-data-[collapsible=icon]/sidebar:hidden")
                    .child(
                        el("span")
                            .attr("data-testid", "signed-in-name")
                            .class("truncate text-[13px] leading-tight font-medium")
                            .text(person.label()),
                    )
                    .child(person.subtitle().as_deref().map(|s| {
                        Html::from(el("span").class("truncate text-[11.5px] leading-tight text-muted").text(s))
                    }))
            } else {
                el("span")
                    .attr("data-testid", "signed-in-name")
                    .class("hidden max-w-[12rem] truncate sm:inline")
                    .text(person.label())
            })
            .when(!full, |s| {
                s.child(icon(
                    icons::ARROW_DOWN_01,
                    14,
                    "text-faint transition-[rotate] duration-150 ease-snap group-open/person:rotate-180 max-sm:hidden",
                ))
            })
            .into()
    }

    /// One entry that goes to another page of the frame, named by `key`.
    fn link(&self, path: &str, glyph: &'static str, key: &str) -> Html {
        el("a")
            .attr("role", "menuitem")
            .attr("href", &href(path))
            .class(MENU_ITEM)
            .child(icon(glyph, 14, ""))
            .child(el("span").class("flex-1").text(&self.frame.m().t(key)))
            .into()
    }

    /// Sign out: a form, since it changes something.
    fn sign_out(&self) -> Html {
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
                    .child(
                        el("span")
                            .class("flex-1 text-left")
                            .text(&self.frame.m().t("shell.signOut")),
                    ),
            )
            .into()
    }
}
