//! The page without JavaScript, drawn by the log reader itself: every other
//! such page is lososd's, and this one has to work while lososd does not.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use losos_page::html::{el, Html};
use losos_page::i18n::Messages;
use losos_page::logs::{self as pane, Filter, Pane, Source};
use losos_page::nav;
use losos_page::shell::{self, Assets, Frame, NavEntry, Prefs};
use losos_page::ui;

use crate::asked::Asked;

mod look;
mod shown;
#[cfg(test)]
mod tests;

pub use look::Look;
pub use shown::Shown;

/// One request's page, before the journal is read.
pub struct Screen {
    messages: Messages,
    prefs: Prefs,
    assets: Assets,
    here: String,
}

impl Screen {
    #[must_use]
    pub fn new(look: Look, messages: Messages, assets: Assets) -> Self {
        Self {
            messages,
            assets,
            here: look.here().into(),
            prefs: look.into_prefs(),
        }
    }

    #[must_use]
    pub fn messages(&self) -> &Messages {
        &self.messages
    }

    /// What the page shows of a request that is no filter.
    #[must_use]
    pub fn bad_filter(&self) -> Shown {
        Shown::because(self.messages.t("logs.badFilter"))
    }

    /// The page the sign-in form comes back to is `next`.
    #[must_use]
    pub fn at(self, next: String) -> Self {
        Self { here: next, ..self }
    }

    /// `sources`, by the names the person reads.
    fn sources(&self, ids: Vec<String>) -> Vec<Source> {
        ids.into_iter()
            .map(|id| {
                let name = self.messages.t(&format!("logs.source.{id}"));
                Source::new(id, name)
            })
            .collect()
    }

    /// The box's frame around a page nobody is signed in to.
    fn frame<'a>(&'a self, title: &'a str) -> Frame<'a> {
        Frame::build()
            .m(&self.messages)
            .assets(&self.assets)
            .prefs(&self.prefs)
            .here(&self.here)
            .title(title)
            .person(None)
            .nav(&[])
            .tabs(nav::TABS)
            .rail_moved(false)
            .refresh(None)
            .pins(None)
            .page(None)
            .box_name(None)
            .done()
    }

    /// The spare key's form. `login` offers LosOS Login too, and `wrong`
    /// says that the last key was not the box's.
    #[must_use]
    pub fn sign_in(&self, login: bool, wrong: bool) -> Html {
        let title = self.messages.t("logs.signIn.title");
        let form = pane::SignIn::sign_in(&self.messages, &self.here, wrong, login);
        shell::page(&self.frame(&title), form)
    }

    /// `main` under the pane's title, for the person lososd knows as `asked`.
    /// `refresh` is how many seconds until the page asks again by itself.
    fn signed_in(&self, asked: &Asked, nav: &[NavEntry], main: Html, refresh: Option<u32>) -> Html {
        let title = self.messages.t("settings.panes.logs.label");
        let person = asked.me().person(&self.messages);
        let mut assets = self.assets.clone();
        if asked.up() {
            let lang = self.messages.locale().code();
            assets
                .styles_mut()
                .push(format!("/basic/counts.css?lang={lang}"));
        }
        let frame = (self.frame(&title))
            .with_assets(&assets)
            .with_person(Some(&person))
            .with_nav(nav)
            .with_pins(asked.pins())
            .with_refresh(refresh);
        shell::page(&frame, main)
    }

    fn nav(&self, asked: &Asked, office: bool) -> Vec<NavEntry> {
        let me = asked.me();
        nav::nav(me, &self.messages, "/settings/logs", office && !me.locked())
    }

    fn header(&self) -> Html {
        ui::pane_header(
            &self.messages.t("settings.panes.logs.label"),
            &self.messages.t("settings.panes.logs.summary"),
        )
    }

    /// What someone who is no administrator gets.
    #[must_use]
    pub fn denied(&self, asked: &Asked, office: bool) -> Html {
        let main = self.header().with(pane::SignIn::denied(&self.messages));
        self.signed_in(asked, &self.nav(asked, office), main, None)
    }

    /// The lines, under the filter that asked for them.
    #[must_use]
    pub fn lines(
        &self,
        asked: &Asked,
        office: bool,
        filter: &Filter,
        ids: Vec<String>,
        shown: &Shown,
    ) -> Html {
        let body = pane::pane(
            &Pane::build()
                .m(&self.messages)
                .filter(filter)
                .sources(&self.sources(ids))
                .lines(shown.lines())
                .older(shown.older())
                .lososd_down(!asked.up())
                .error(shown.error())
                .done(),
        );
        let main = el("div")
            .attr("data-pane", "logs")
            .child(self.header())
            .child(body);
        let refresh = filter.follow().then_some(5);
        self.signed_in(asked, &self.nav(asked, office), Html::from(main), refresh)
    }
}
