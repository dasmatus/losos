//! components/app-shell.tsx's frame without a script: the sidebar runs the
//! whole height of the window, flush with its left edge, with the box's
//! logo, name and status at its head and the person at its foot, and
//! `main` takes the rest of the width. No bar runs across the top.

use crate::html::{el, Html};
use crate::icons;
use crate::person_menu::PersonMenu;
use crate::shell::{self, Frame};
use crate::ui::icon;
use alloc::{format, string::ToString};

/// The frame's sidebar, drawn beside the page or in the phone's sheet.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Sidebar<'f, 'a> {
    frame: &'f Frame<'a>,
}

impl Sidebar<'_, '_> {
    /// The sidebar and `main` side by side, full bleed.
    #[must_use]
    pub fn beside(&self, main: Html) -> Html {
        let f = self.frame;
        let rail = f.prefs().rail();
        el("div")
            .attr("data-slot", "sidebar-wrapper")
            .attr("data-shell-body", "")
            .class("group/sidebar-wrapper flex min-h-dvh w-full")
            .child(
                el("nav")
                    .attr("data-slot", "sidebar")
                    .attr("data-state", if rail { "collapsed" } else { "expanded" })
                    .attr("data-collapsible", if rail { "icon" } else { "" })
                    .attr_opt(
                        "data-moved",
                        f.rail_moved().then_some(if rail { "in" } else { "out" }),
                    )
                    .attr("aria-label", &f.m().t("shell.nav.label"))
                    .class("group/sidebar sticky top-0 flex h-dvh w-(--sidebar-width) shrink-0 flex-col self-start border-r border-line bg-sunk transition-[width] duration-200 ease-out data-[collapsible=icon]:w-(--sidebar-width-icon) max-md:hidden")
                    .child(self.header())
                    .child(shell::menu_list(f, "d", rail))
                    .child(self.footer(false)),
            )
            .child(
                el("main")
                    .class("min-w-0 flex-1 px-4 py-5 pb-[calc(3rem+var(--bottom-nav,0px))] sm:px-6")
                    .child(main),
            )
            .into()
    }

    /// The head: the logo, the box's name and whether it answers, search
    /// and the button that narrows the panel to a rail.
    fn header(&self) -> Html {
        let f = self.frame;
        let m = f.m();
        let rail = f.prefs().rail();
        let label = m.t(if rail {
            "shell.nav.expand"
        } else {
            "shell.nav.collapse"
        });
        let name = f
            .box_name()
            .map_or_else(|| m.t("home.header.thisBox"), str::to_string);
        let word = m.t("home.header.answering");
        let tip = if rail {
            format!("{name} · {word}")
        } else {
            m.t("shell.logoTip")
        };
        el("header")
            .attr("data-slot", "sidebar-header")
            .class("flex shrink-0 flex-col gap-2 px-2 pt-2")
            .child(
                el("div")
                    .class("flex items-center gap-2 group-data-[collapsible=icon]/sidebar:flex-col")
                    .child(
                        el("a")
                            .attr("href", &shell::href("/"))
                            .attr("aria-label", &tip)
                            .attr("title", &tip)
                            .class("inline-flex shrink-0 rounded-full focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent")
                            .child(
                                el("img")
                                    .attr("src", f.assets().logo())
                                    .attr("alt", "LosOS")
                                    .attr("width", "32")
                                    .attr("height", "32")
                                    .class("size-8"),
                            ),
                    )
                    .child(
                        el("div")
                            .attr("data-testid", "sidebar-box-status")
                            .attr("data-health", "ok")
                            .class("min-w-0 flex-1 group-data-[collapsible=icon]/sidebar:hidden")
                            .child(
                                el("p")
                                    .attr("data-testid", "sidebar-box-name")
                                    .class("truncate text-[13px] leading-tight font-semibold text-ink")
                                    .text(&name),
                            )
                            .child(
                                el("p")
                                    .class("mt-0.5 flex min-w-0 items-center gap-1.5 truncate text-[11.5px] leading-tight text-muted")
                                    .child(
                                        el("span")
                                            .attr("aria-hidden", "true")
                                            .class("inline-block size-2 shrink-0 rounded-full bg-ok"),
                                    )
                                    .child(el("span").text(&word)),
                            ),
                    )
                    .child(Self::search(&m.t("palette.open").replace(" ({shortcut})", "")))
                    .child(
                        shell::prefs_form(f).class("contents").child(
                            el("button")
                                .attr("type", "submit")
                                .attr("name", "rail")
                                .attr("value", if rail { "0" } else { "1" })
                                .attr("data-slot", "sidebar-trigger")
                                .attr("aria-label", &label)
                                .attr("title", &label)
                                .attr("aria-expanded", if rail { "false" } else { "true" })
                                .class(shell::SIDEBAR_ICON_BUTTON)
                                .child(icon(icons::SIDEBAR_LEFT, 17, "")),
                        ),
                    ),
            )
            .into()
    }

    /// The palette's compact button, which is the search page here.
    #[must_use]
    pub fn search(label: &str) -> Html {
        el("a")
            .attr("href", &format!("{}/search", shell::BASE))
            .attr("aria-label", label)
            .attr("title", label)
            .class(shell::SIDEBAR_ICON_BUTTON)
            .class("ml-auto group-data-[collapsible=icon]/sidebar:ml-0")
            .child(icon(icons::SEARCH_01, 16, ""))
            .into()
    }

    /// The foot: the person and their menu, or the display menu for a
    /// visitor. `sheet` is the phone's copy, which never narrows.
    #[must_use]
    pub fn footer(&self, sheet: bool) -> Html {
        let f = self.frame;
        el("div")
            .attr("data-slot", "sidebar-footer")
            .class("mt-auto flex shrink-0 flex-col gap-2 border-t border-line/70 p-2")
            .when(sheet, |d| d.class("px-0"))
            .child(
                el("div")
                    .attr("data-testid", "sidebar-account-footer")
                    .class("flex flex-row items-center gap-1 group-data-[collapsible=icon]/sidebar:flex-col-reverse")
                    .child(match f.person() {
                        Some(p) => PersonMenu::build()
.frame(f)
.person(p)
.full(true)
.done().render(),
                        None => shell::display_menu(f),
                    }),
            )
            .into()
    }
}
