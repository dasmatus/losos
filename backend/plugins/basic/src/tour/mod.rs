//! The tour for a browser that runs no JavaScript, at `/basic/tour`: the
//! steps of the script page's tour (admin-ui/app/src/tour/steps.ts) as a
//! list of cards, each with its title and sentence, and a link to where it
//! lives. The owner's tour for an administrator and the spare key, the
//! member's for everyone else; a step needing a feature only where it is.

use alloc::{format, vec::Vec};

pub mod facts;
pub mod step;

use crate::host::Host;
use crate::view::Ctx;
pub use facts::{Audience, Facts};
use losos_page::html::{el, Html};
use losos_page::i18n::Var;
use losos_page::icons;
use losos_page::shell;
use losos_page::ui;
pub use step::Step;

/// This person's tour on this box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tour {
    pub steps: Vec<Step>,
}

impl Tour {
    #[must_use]
    pub fn new(audience: Audience, facts: &Facts) -> Tour {
        let steps = Step::every()
            .into_iter()
            .filter(|s| s.shown(audience, facts))
            .collect();
        Tour { steps }
    }

    /// `GET /basic/tour`: the page for whoever is signed in.
    pub fn page(host: &mut dyn Host, ctx: &Ctx) -> Html {
        Tour::new(Audience::of(&ctx.me), &Facts::read(host, &ctx.me)).render(ctx)
    }

    /// The page: a heading, then a card per step.
    #[must_use]
    pub fn render(&self, ctx: &Ctx) -> Html {
        let m = &ctx.m;
        let total = self.steps.len();
        let cards = self.steps.iter().enumerate().map(|(i, step)| {
            let key = step.key();
            let title = m.t(&format!("tour.{key}.title"));
            let number = |n: usize| Var::Number(i64::try_from(n).unwrap_or(i64::MAX));
            let count = m.tv(
                "tour.count",
                &[("n", number(i + 1)), ("total", number(total))],
            );
            let heading = match step.place() {
                Some((path, _)) => el("a")
                    .attr("href", &shell::href(path))
                    .class("text-accent hover:underline")
                    .text(&title),
                None => el("span").text(&title),
            };
            let glyph = step.place().map_or(icons::COMPASS_01, |(_, g)| g);
            el("li").attr("data-tour-step", key).child(
                ui::card().child(
                    el("div")
                        .class("flex gap-3 p-5")
                        .child(
                            el("span")
                                .class("mt-0.5 text-accent")
                                .child(ui::icon(glyph, 18, "")),
                        )
                        .child(
                            el("div")
                                .class("flex min-w-0 flex-col gap-1")
                                .child(
                                    el("span")
                                        .class("numeric text-[12px] text-ink")
                                        .text(&count),
                                )
                                .child(el("h2").class("text-[15px] font-semibold").child(heading))
                                .child(
                                    el("p")
                                        .class("text-[13.5px] leading-snug text-ink")
                                        .text(&m.t(&format!("tour.{key}.body"))),
                                ),
                        ),
                ),
            )
        });
        el("div")
            .attr("data-basic-tour", "")
            .child(
                el("h1")
                    .class("mb-4 text-[19px] leading-tight font-semibold tracking-tight")
                    .text(&m.t("tour.menu.take")),
            )
            .child(el("ol").class("grid gap-3 lg:grid-cols-2").children(cards))
            .into()
    }
}

#[cfg(test)]
mod tests;
