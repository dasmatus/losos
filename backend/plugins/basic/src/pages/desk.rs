//! The Overview's greeting and desk without a script (src/home/ in the
//! admin page). Recent files, pull requests and issues are read by the
//! page from LosOS Cloud and LosOS Repos, which only nginx may open, so
//! here each card is the way into its app; the quick message is a form
//! that opens LosOS Chat with the text, as the page's Send does.

use crate::host::Host;
use crate::view::Ctx;
use losos_page::html::{el, Html};
use losos_page::i18n::Var;
use losos_page::icons;
use losos_page::ui::{self, Size, Variant};
use serde_json::Value;

/// One card of the desk: its id, glyph, title, tooltip and address.
struct Card<'a> {
    id: &'a str,
    glyph: &'a str,
    title: String,
    about: String,
    more: &'a str,
}

/// The greeting and the four cards, read for the person signed in.
pub struct Desk {
    /// Everyone Chat can reach but the person, as (Matrix ID, name).
    people: Vec<(String, String)>,
}

impl Desk {
    /// Who the quick message can go to (`GET /api/chat/people`).
    pub fn read(host: &mut dyn Host, ctx: &Ctx) -> Desk {
        let mine = ctx.me.name.as_deref().map(|n| format!("@{n}:"));
        let people = if ctx.me.shared.iter().any(|s| s == "chat") {
            host.get("/api/chat/people")
                .and_then(|v| v["people"].as_array().cloned())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        Desk {
            people: people
                .iter()
                .filter_map(Self::person)
                .filter(|(id, _)| mine.as_deref().is_none_or(|m| !id.starts_with(m)))
                .collect(),
        }
    }

    fn person(row: &Value) -> Option<(String, String)> {
        Some((
            row["userId"].as_str()?.to_string(),
            row["displayName"].as_str()?.to_string(),
        ))
    }

    /// "Hello, Matus" and, under it, the box's name and that it answers.
    /// The box does not know the reader's clock, so it says hello.
    #[must_use]
    pub fn greeting(ctx: &Ctx, host_name: &str) -> Html {
        let m = &ctx.m;
        let name = ctx
            .me
            .display_name
            .as_deref()
            .filter(|n| !n.trim().is_empty())
            .or(ctx.me.name.as_deref());
        let hello = name.map_or_else(
            || m.t("home.greeting.hello"),
            |n| m.tv("home.greeting.hello.named", &[("name", Var::from(n))]),
        );
        el("header")
            .class("flex flex-wrap items-end gap-x-4 gap-y-2 animate-fade-in lg:col-span-2")
            .child(
                el("div")
                    .class("min-w-0 flex-1")
                    .child(el("h1").attr("data-testid", "overview-greeting").class("text-[26px] leading-tight font-semibold tracking-tight text-ink").text(&hello))
                    .child(el("p").attr("data-testid", "overview-question").class("mt-1 text-[17px] leading-snug text-ink").text(&m.t("home.greeting.question")))
                    .child(
                        el("p")
                            .class("mt-1 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[12.5px] text-muted")
                            .child(el("span").attr("data-testid", "overview-box-name").class("numeric font-medium text-ink").text(host_name))
                            .child(el("span").class("inline-flex items-center gap-1.5").child(ui::dot("ok")).text(&m.t("home.header.answering"))),
                    ),
            )
            .into()
    }

    /// A desk card by its block name, or nothing for another name.
    #[must_use]
    pub fn card(&self, ctx: &Ctx, block: &str) -> Html {
        let m = &ctx.m;
        let (id, glyph, key, more) = match block {
            "RecentFiles" => ("files", icons::CLOCK_01, "files", "/cloud/recent"),
            "QuickMessage" if !self.people.is_empty() => {
                ("message", icons::BUBBLE_CHAT, "message", "/chat/")
            }
            "Repos" if ctx.me.name.is_some() => ("repos", icons::GIT_BRANCH, "repos", "/repos/"),
            "Boards" if ctx.me.name.is_some() => {
                ("boards", icons::TASK_DONE_01, "boards", "/repos/issues")
            }
            _ => return Html::new(),
        };
        let card = Card {
            id,
            glyph,
            title: m.t(&format!("home.desk.{key}.title")),
            about: m.t(&format!("home.desk.{key}.about")),
            more,
        };
        let body = if id == "message" {
            self.message(ctx)
        } else {
            Self::open(ctx, &card)
        };
        Self::frame(&card, body)
    }

    fn frame(card: &Card<'_>, body: Html) -> Html {
        let head = el("div")
            .class("flex items-center gap-2.5 px-5 pt-4 pb-2")
            .child(
                el("span")
                    .class("flex size-7 shrink-0 items-center justify-center rounded-control bg-accent-wash text-accent")
                    .child(ui::icon(card.glyph, 16, "")),
            )
            .child(
                el("h2")
                    .attr("id", &format!("desk-{}", card.id))
                    .attr("title", &card.about)
                    .class("min-w-0 flex-1 truncate text-[15px] leading-tight font-semibold text-ink")
                    .text(&card.title),
            );
        ui::card()
            .attr("data-desk", card.id)
            .attr("aria-labelledby", &format!("desk-{}", card.id))
            .class("flex min-w-0 flex-col overflow-hidden")
            .child(head)
            .child(
                el("div")
                    .class("flex min-h-0 flex-1 flex-col px-2 pb-3")
                    .child(body),
            )
            .into()
    }

    /// The way into the app the card is about.
    fn open(ctx: &Ctx, card: &Card<'_>) -> Html {
        el("div")
            .class("flex flex-1 flex-col items-start gap-2 px-3 py-2 text-[13px] text-ink")
            .child(
                el("a")
                    .attr("href", card.more)
                    .class("text-[13px] font-medium text-accent underline-offset-4 hover:underline")
                    .text(&ctx.m.t("home.desk.seeAll")),
            )
            .into()
    }

    /// The quick message: to whom, the text, and Send, which opens Chat.
    fn message(&self, ctx: &Ctx) -> Html {
        let m = &ctx.m;
        el("form")
            .attr("method", "get")
            .attr("action", "/chat/")
            .class("flex flex-1 flex-col gap-2 px-3 py-1")
            .child(el("label").attr("for", "quick-message-to").class("sr-only").text(&m.t("home.desk.message.to")))
            .child(ui::native_select("quick-message-to", "with", &self.people, ""))
            .child(
                el("textarea")
                    .attr("name", "text")
                    .attr("required", "")
                    .attr("maxlength", "4000")
                    .attr("aria-label", &m.t("home.desk.message.text"))
                    .attr("placeholder", &m.t("home.desk.message.placeholder"))
                    .class("min-h-[4.5rem] w-full min-w-0 resize-y rounded-control border border-line bg-surface px-3 py-2 text-sm leading-snug text-ink placeholder:text-faint"),
            )
            .child(ui::button(Variant::Primary, Size::Md).attr("type", "submit").class("self-end").text(&m.t("home.desk.message.send")))
            .into()
    }
}
