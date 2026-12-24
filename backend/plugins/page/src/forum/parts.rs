use super::{el, icons, ui, Context, El, Html, Messages, Site, Size, Var, Variant};
use alloc::format;
use alloc::string::{String, ToString};

/// Messages looked up for a page.
pub struct Words;

impl Words {
    pub(super) fn t(m: &Messages, key: &str) -> String {
        m.t(key)
    }

    /// A count with its noun in the right form: "1 topic", "3 posts".
    pub(super) fn count(m: &Messages, key: &str, n: i64) -> String {
        m.tv(key, &[("count", Var::Number(n))])
    }
}

/// Where each Forum and blog page lives.
pub struct Links;

impl Links {
    pub(super) fn link(href: &str, text: &str) -> El {
        el("a")
            .attr("href", href)
            .class("text-ink underline-offset-4 hover:text-accent hover:underline")
            .text(text)
    }

    #[must_use]
    pub fn topic(id: i64) -> String {
        format!("{}/t/{id}", Site::Forum)
    }

    #[must_use]
    pub fn category(slug: &str) -> String {
        format!("{}/c/{slug}", Site::Forum)
    }

    #[must_use]
    pub fn blog(name: &str) -> String {
        format!("{}/{name}", Site::Blog)
    }

    #[must_use]
    pub fn article(name: &str, slug: &str) -> String {
        format!("{}/{name}/{slug}", Site::Blog)
    }
}

/// The parts many pages share.
pub struct Pieces;

impl Pieces {
    /// components/ui/textarea.tsx's Textarea.
    #[must_use]
    pub fn textarea(id: &str, name: &str, value: &str, rows: u32) -> El {
        el("textarea")
            .attr("data-slot", "textarea")
            .attr("id", id)
            .attr("name", name)
            .attr("rows", &rows.to_string())
            .class("min-h-20 w-full rounded-control border border-line bg-surface px-3 py-2 text-sm leading-relaxed text-ink placeholder:text-faint transition-[border-color,box-shadow] duration-150 hover:border-muted/60 focus-visible:border-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/35 disabled:cursor-not-allowed disabled:bg-sunk")
            .text(value)
    }

    pub(super) fn form(action: &str) -> El {
        el("form")
            .attr("method", "post")
            .attr("action", action)
            .class("flex flex-col gap-3")
    }

    /// The words of a post or an article, in the look pages give MDX text.
    pub(super) fn body(html: &str) -> Html {
        el("div")
            .class("mdx-document mdx-page-text min-w-0 break-words")
            .child(Html::trusted(html))
            .into()
    }

    /// Breadcrumbs: Forum › Category › …
    pub(super) fn crumbs(parts: &[(&str, Option<String>)]) -> Html {
        let mut nav = el("nav")
            .attr("aria-label", "breadcrumb")
            .class("mb-2 flex flex-wrap items-center gap-1.5 text-[12.5px] text-muted");
        for (i, (label, href)) in parts.iter().enumerate() {
            if i > 0 {
                nav = nav.child(el("span").attr("aria-hidden", "true").text("›"));
            }
            nav = nav.child(match href {
                Some(h) => Links::link(h, label),
                None => el("span")
                    .attr("aria-current", "page")
                    .class("text-ink")
                    .text(label),
            });
        }
        nav.into()
    }

    /// The notices above every page: the closed gate, a sign-in link, what
    /// the last form did.
    #[must_use]
    pub fn notices(m: &Messages, c: &Context<'_>) -> Html {
        let mut out = Html::new();
        if let Some((tone, text)) = &c.flash {
            out.push(
                ui::alert(
                    tone,
                    Some(if *tone == "crit" {
                        icons::ALERT_02
                    } else {
                        icons::CHECKMARK_CIRCLE_02
                    }),
                    None,
                    Html::text(text),
                )
                .attr("data-forum-flash", tone)
                .class("mb-4"),
            );
        }
        if let Some(reason) = c.closed {
            out.push(
                ui::alert(
                    "warn",
                    Some(icons::INFORMATION_CIRCLE),
                    Some(&Words::t(m, "forum.closed.title")),
                    Html::text(reason),
                )
                .attr("data-forum-closed", "")
                .class("mb-4"),
            );
        } else if !c.viewer.signed_in() {
            if let Some(href) = &c.sign_in {
                out.push(
                    el("p")
                        .attr("data-forum-sign-in", "")
                        .class("mb-4 text-[13px] text-muted")
                        .child(
                            ui::link_button(href, Variant::Outline, Size::Sm)
                                .text(&Words::t(m, "forum.signIn")),
                        )
                        .child(
                            el("span")
                                .class("ml-2")
                                .text(&Words::t(m, "forum.signInWhy")),
                        ),
                );
            }
        }
        out
    }

    pub(super) fn can_write(c: &Context<'_>) -> bool {
        c.viewer.signed_in() && c.closed.is_none()
    }

    /// The Forum's own places for a visitor; a person of the box has them in
    /// the sidebar's Forum fold instead.
    pub(super) fn tabs(m: &Messages, c: &Context<'_>, here: &str) -> Html {
        if c.viewer.signed_in() {
            return Html::new();
        }
        let tab = |href: &str, key: &str| {
            el("a")
                .attr("href", href)
                .attr_opt("aria-current", (href == here).then_some("page"))
                .class("rounded-control px-3 py-1.5 text-[13px] font-medium text-muted transition-colors hover:bg-sunk hover:text-ink aria-[current=page]:bg-accent-wash aria-[current=page]:text-accent")
                .text(&Words::t(m, key))
        };
        el("nav")
            .class("mb-4 flex flex-wrap gap-1")
            .child(tab(&format!("{}/", Site::Forum), "forum.tab.categories"))
            .child(tab(&format!("{}/latest", Site::Forum), "forum.tab.latest"))
            .child(tab(&format!("{}/", Site::Blog), "forum.tab.blogs"))
            .into()
    }
}
