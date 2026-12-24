use super::{
    el, ui, Context, Html, Links, Messages, Pieces, PostView, Site, Size, TopicView, Variant,
    Views, Words,
};
use alloc::format;
use alloc::string::{String, ToString};

// ── A topic ─────────────────────────────────────────────────────────────

// ── A channel ───────────────────────────────────────────────────────────

impl Views {
    pub(super) fn post_card(
        m: &Messages,
        c: &Context<'_>,
        p: &PostView,
        action_base: &str,
    ) -> Html {
        let mine = c.viewer.is(&p.author);
        let may_change = (mine || c.viewer.admin) && c.closed.is_none();
        let mut head = el("div")
            .class("mb-2 flex flex-wrap items-center gap-2 text-[12.5px] text-muted")
            .child(
                el("span")
                    .class("flex size-6 items-center justify-center rounded-full bg-accent-wash text-[12px] font-semibold text-accent")
                    .attr("aria-hidden", "true")
                    .text(&p.author_label.chars().find(|c| c.is_alphanumeric()).map_or_default(|c| c.to_uppercase().collect::<String>())),
            )
            .child(el("span").class("font-medium text-ink").text(&p.author_label))
            .child(el("a").attr("href", &format!("#p{}", p.id)).class("hover:text-accent").child(el("time").text(&p.when)));
        if p.edited {
            head = head.child(el("span").text(&Words::t(m, "forum.edited")));
        }
        if p.remote {
            head = head.child(ui::badge(
                ui::Tone::Outline,
                &Words::t(m, "forum.fediverse"),
            ));
        }
        let mut card = el("article")
            .id(&format!("p{}", p.id))
            .attr("data-post", &p.id.to_string())
            .class("scroll-mt-20 rounded-card border border-line bg-surface p-4 shadow-card")
            .child(head)
            .child(Pieces::body(&p.html));
        if may_change {
            let mut tools = el("div").class("mt-3 flex flex-wrap gap-2 border-t border-hair pt-3");
            if !p.remote && mine {
                tools = tools.child(
                    el("details")
                        .class("w-full")
                        .child(
                            el("summary")
                                .class("cursor-pointer text-[12.5px] text-muted hover:text-ink")
                                .text(&Words::t(m, "forum.edit")),
                        )
                        .child(
                            Pieces::form(&format!("{action_base}/posts/{}/edit", p.id))
                                .class("mt-2")
                                .child(
                                    Pieces::textarea(&format!("edit-{}", p.id), "body", &p.body, 5)
                                        .attr("required", ""),
                                )
                                .child(
                                    el("div").child(
                                        ui::button(Variant::Secondary, Size::Sm)
                                            .text(&Words::t(m, "forum.save")),
                                    ),
                                ),
                        ),
                );
            }
            tools = tools.child(
                el("form")
                    .attr("method", "post")
                    .attr("action", &format!("{action_base}/posts/{}/delete", p.id))
                    .child(ui::button(Variant::Ghost, Size::Xs).text(&Words::t(m, "forum.delete"))),
            );
            card = card.child(tools);
        }
        card.into()
    }

    pub(super) fn reply_form(m: &Messages, action: &str, key: &str) -> Html {
        Pieces::form(action)
            .attr("data-forum-reply", "")
            .class("mt-4 rounded-card border border-line bg-surface p-4 shadow-card")
            .child(
                ui::field()
                    .child(ui::field_label("reply-body", &Words::t(m, key)))
                    .child(Pieces::textarea("reply-body", "body", "", 4).attr("required", ""))
                    .child(ui::field_description(&Words::t(m, "forum.markdown"))),
            )
            .child(
                el("div")
                    .child(ui::button(Variant::Primary, Size::Sm).text(&Words::t(m, "forum.post"))),
            )
            .into()
    }

    #[must_use]
    pub fn topic(
        m: &Messages,
        c: &Context<'_>,
        topic: &TopicView,
        posts: &[PostView],
        page: usize,
        more: bool,
    ) -> Html {
        let base = Links::topic(topic.id);
        let mut out = Pieces::crumbs(&[
            (
                &Words::t(m, "forum.title"),
                Some(format!("{}/", Site::Forum)),
            ),
            (&topic.category_name, Some(Links::category(&topic.category))),
            (&topic.title, None),
        ]);
        let mut title = el("div")
            .class("mb-4 flex flex-wrap items-center gap-2")
            .child(
                el("h1")
                    .class("text-[19px] leading-tight font-semibold tracking-tight")
                    .text(&topic.title),
            );
        if topic.pinned {
            title = title.child(ui::badge(ui::Tone::Local, &Words::t(m, "forum.pinned")));
        }
        if topic.locked {
            title = title.child(ui::badge(ui::Tone::Neutral, &Words::t(m, "forum.locked")));
        }
        out.push(title);
        if let Some(url) = &topic.url {
            out.push(
                el("p")
                    .class("-mt-2 mb-4 text-[13px] text-muted")
                    .text(&format!("{} ", Words::t(m, "forum.under")))
                    .child(Links::link(url, url)),
            );
        }
        out.push(Pieces::notices(m, c));
        if c.viewer.admin && c.closed.is_none() {
            let toggle = |field: &str, on: bool, key: &str| {
                el("form")
                    .attr("method", "post")
                    .attr("action", &format!("{base}/moderate"))
                    .child(ui::hidden(field, if on { "0" } else { "1" }))
                    .child(ui::button(Variant::Secondary, Size::Xs).text(&Words::t(m, key)))
            };
            out.push(
                el("div")
                    .attr("data-forum-moderate", "")
                    .class("mb-4 flex flex-wrap gap-2")
                    .child(toggle(
                        "pinned",
                        topic.pinned,
                        if topic.pinned {
                            "forum.unpin"
                        } else {
                            "forum.pin"
                        },
                    ))
                    .child(toggle(
                        "locked",
                        topic.locked,
                        if topic.locked {
                            "forum.unlock"
                        } else {
                            "forum.lock"
                        },
                    )),
            );
        }
        out.push(
            el("div")
                .class("flex flex-col gap-3")
                .children(posts.iter().map(|p| Views::post_card(m, c, p, &base))),
        );
        out.push(Views::pager(m, &base, page, more));
        if Pieces::can_write(c) && (!topic.locked || c.viewer.admin) && !more {
            out.push(Views::reply_form(
                m,
                &format!("{base}/replies"),
                "forum.reply",
            ));
        } else if topic.locked {
            out.push(
                el("p")
                    .class("mt-4 text-[13px] text-muted")
                    .text(&Words::t(m, "forum.lockedNote")),
            );
        }
        el("div").attr("data-forum", "topic").child(out).into()
    }
}
