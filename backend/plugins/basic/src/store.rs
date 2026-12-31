//! The Store (admin-ui/app/src/store/) without a script, at `/basic/apps`:
//! the same pages in the same tables, a `?view=` each. Install, Remove and
//! Share are forms posted back to the page, and what the script page asks
//! in a dialog is asked in one that an address opens.

use alloc::{format, string::String};

mod apps;
mod asked;
mod catalogue;
mod change;
mod flash;
mod groups;
mod install;
mod installed;
mod item;
mod moment;
mod share_dialogs;
mod sharing;
mod shelf;

pub(crate) use asked::Asked;
pub(crate) use change::Change;
pub(crate) use flash::Flash;

use crate::host::Host;
use crate::view::Ctx;
use crate::web;
use losos_page::html::{el, Html};
use losos_page::i18n::{Messages, Var};
use losos_page::icons;
use losos_page::store_view::StoreView;
use losos_page::ui::{self, Size, Variant};
use losos_plugin::Response;
use shelf::Shelf;

/// One page of the Store, read for the person who opened it.
pub(crate) struct Store<'c> {
    ctx: &'c Ctx,
    asked: &'c Asked,
    shelf: Shelf,
}

impl<'c> Store<'c> {
    pub(crate) fn read(host: &mut dyn Host, ctx: &'c Ctx, asked: &'c Asked) -> Self {
        Self {
            ctx,
            asked,
            shelf: Shelf::read(host, asked, ctx.me().admin()),
        }
    }

    /// Reads what failed once more, then back to the page, whose address
    /// does not ask for it again when the browser reloads it.
    pub(crate) fn reread(host: &mut dyn Host, asked: &Asked, admin: bool) -> Response {
        Shelf::reread(host, asked, admin);
        web::see_other(&asked.view().href())
    }

    /// Whether more is coming, so the page looks again by itself. Not while
    /// a dialog is open: that would empty what is being typed into it.
    pub(crate) fn again(&self) -> bool {
        !self.asked.asks() && (self.shelf.refreshing() || self.shelf.working())
    }

    pub(crate) fn title(&self) -> String {
        self.messages().t(&self.asked.view().label())
    }

    /// The page: its head, its rows and the dialog its address opens.
    pub(crate) fn main(&self) -> Html {
        let body = match self.asked.view() {
            StoreView::All => self.landing(),
            StoreView::Installed => self.installed(),
            StoreView::Sharing => self.sharing(),
            StoreView::Templates => self.templates(),
            _ => self.catalogue(),
        };
        el("div")
            .attr("data-testid", "store-page")
            .attr("data-view", self.asked.view().id())
            .class("mx-auto flex w-full max-w-5xl flex-col gap-4")
            .child(self.head())
            .child(body)
            .child(self.dialog())
            .into()
    }

    /// The title, what the page is for as a hint on it, and its main button.
    fn head(&self) -> Html {
        let m = self.messages();
        let title = el("h1")
            .class("text-[19px] leading-tight font-semibold tracking-tight")
            .text(&self.title());
        let about = match self.asked.view() {
            StoreView::Mcp => Some("storeMcps.intro"),
            StoreView::Services | StoreView::Automation | StoreView::Files | StoreView::Media => {
                Some("storeServices.scopeHint")
            }
            StoreView::Skills => Some("storeSkills.intro"),
            StoreView::Templates => Some("storeTemplates.intro"),
            StoreView::Sharing => Some("storeSharing.intro"),
            StoreView::All | StoreView::Installed => None,
        };
        let head = el("header")
            .class("flex min-h-9 flex-wrap items-center gap-3")
            .child(match about {
                Some(key) => ui::hint(title, &m.t(key), "store-about"),
                None => title.into(),
            });
        if self.asked.view() == StoreView::Sharing {
            head.child(self.sharing_buttons()).into()
        } else {
            head.into()
        }
    }

    /// The dialog the address opens, over the page.
    fn dialog(&self) -> Html {
        if let Some(id) = self.asked.install().as_deref() {
            return self.install_dialog(id);
        }
        if let Some(release) = self.asked.remove().as_deref() {
            return self.remove_dialog(release);
        }
        if self.asked.share() && self.ctx.me().admin() {
            return self.share_dialog();
        }
        if self.asked.open().is_some() {
            return self.open_dialog();
        }
        Html::new()
    }

    fn messages(&self) -> &Messages {
        self.ctx.m()
    }

    /// A part of a page under its own title.
    fn section(title: &str, action: Html, body: Html) -> Html {
        el("section")
            .class("flex flex-col gap-2")
            .child(
                el("div")
                    .class("flex min-h-8 items-center justify-between gap-3")
                    .child(
                        el("h2")
                            .class("text-[15px] leading-snug font-semibold text-ink")
                            .text(title),
                    )
                    .child(action),
            )
            .child(body)
            .into()
    }

    /// What did not load, and the way to read it again.
    fn retry(&self, tone: &str, text: &str) -> Html {
        let sep = if self.asked.view() == StoreView::All {
            '?'
        } else {
            '&'
        };
        let again = format!("{}{sep}again=1", self.asked.view().href());
        let body = el("div")
            .class("flex flex-wrap items-center justify-between gap-x-4 gap-y-2")
            .child(el("span").class("min-w-0 break-words").text(text))
            .child(
                ui::link_button(&again, Variant::Secondary, Size::Xs)
                    .attr("data-testid", "store-retry")
                    .text(&self.messages().t("store.retry")),
            );
        ui::alert(tone, Some(icons::ALERT_02), None, body)
            .attr("data-testid", "store-unread")
            .into()
    }

    /// The line that names the sources that did not load.
    fn unread(&self) -> Html {
        let sources = self.shelf.unread().join(", ");
        if sources.is_empty() {
            return Html::new();
        }
        let vars = [("sources", Var::Text(sources))];
        self.retry("warn", &self.messages().tv("store.unread", &vars))
    }

    /// A page or a part of one with nothing on it, said in one line.
    fn nothing(text: &str) -> Html {
        el("div")
            .attr("data-slot", "empty")
            .attr("data-testid", "store-empty")
            .class("flex min-h-64 w-full flex-col items-center justify-center p-6 text-center text-[15px] font-medium text-ink")
            .text(text)
            .into()
    }
}
