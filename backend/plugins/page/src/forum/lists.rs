use super::{
    el, icons, ui, CategoryView, Context, Html, Links, Messages, Pieces, Site, Size, TopicView,
    Variant, Views, Words,
};
use alloc::{format, string::ToString};

// ── Topic lists ─────────────────────────────────────────────────────────

impl Views {
    pub(super) fn topic_rows(m: &Messages, topics: &[TopicView], show_category: bool) -> Html {
        if topics.is_empty() {
            return ui::empty(
                icons::USER_MULTIPLE,
                &Words::t(m, "forum.empty.title"),
                &Words::t(m, "forum.empty.body"),
            )
            .into();
        }
        let mut rows = ui::group().attr("data-forum-topics", "");
        for topic in topics {
            let mut marks = el("span").class("inline-flex gap-1.5");
            if topic.pinned {
                marks = marks.child(ui::badge(ui::Tone::Local, &Words::t(m, "forum.pinned")));
            }
            if topic.locked {
                marks = marks.child(ui::badge(ui::Tone::Neutral, &Words::t(m, "forum.locked")));
            }
            let mut detail = format!("{} · {}", topic.author, topic.when);
            if show_category {
                detail = format!("{} · {detail}", topic.category_name);
            }
            rows = rows.child(
                ui::row()
                    .attr("data-topic", &topic.id.to_string())
                    .child(
                        el("div")
                            .class("min-w-0 flex-1")
                            .child(
                                el("div")
                                    .class("flex flex-wrap items-center gap-2")
                                    .child(
                                        el("a")
                                            .attr("href", &Links::topic(topic.id))
                                            .class("text-sm font-medium text-ink hover:text-accent")
                                            .text(&topic.title),
                                    )
                                    .child(marks),
                            )
                            .child(
                                el("p")
                                    .class("mt-0.5 text-[12.5px] text-muted")
                                    .text(&detail),
                            ),
                    )
                    .child(ui::row_value(&Words::count(
                        m,
                        "forum.count.replies",
                        topic.replies,
                    ))),
            );
        }
        rows.into()
    }

    pub(super) fn pager(m: &Messages, base: &str, page: usize, more: bool) -> Html {
        if page == 0 && !more {
            return Html::new();
        }
        let mut nav = el("nav").class("mt-3 flex justify-between gap-2");
        nav = nav.child(if page > 0 {
            let prev = if page == 1 {
                base.to_string()
            } else {
                format!("{base}?page={}", page - 1)
            };
            Html::from(
                ui::link_button(&prev, Variant::Secondary, Size::Sm)
                    .text(&Words::t(m, "forum.newer")),
            )
        } else {
            Html::from(el("span"))
        });
        if more {
            nav = nav.child(
                ui::link_button(
                    &format!("{base}?page={}", page + 1),
                    Variant::Secondary,
                    Size::Sm,
                )
                .text(&Words::t(m, "forum.older")),
            );
        }
        nav.into()
    }

    #[must_use]
    pub fn latest(
        m: &Messages,
        c: &Context<'_>,
        topics: &[TopicView],
        page: usize,
        more: bool,
    ) -> Html {
        let base = format!("{}/latest", Site::Forum);
        let mut out = ui::pane_header(
            &Words::t(m, "forum.latest"),
            &Words::t(m, "forum.latestSummary"),
        );
        out.push(Pieces::tabs(m, c, &base));
        out.push(Pieces::notices(m, c));
        out.push(Views::topic_rows(m, topics, true));
        out.push(Views::pager(m, &base, page, more));
        el("div").attr("data-forum", "latest").child(out).into()
    }

    #[must_use]
    pub fn category(
        m: &Messages,
        c: &Context<'_>,
        cat: &CategoryView,
        topics: &[TopicView],
        page: usize,
        more: bool,
    ) -> Html {
        let base = Links::category(&cat.slug);
        let mut out = Pieces::crumbs(&[
            (
                &Words::t(m, "forum.title"),
                Some(format!("{}/", Site::Forum)),
            ),
            (&cat.name, None),
        ]);
        out.push(ui::pane_header(&cat.name, &cat.description));
        out.push(Pieces::notices(m, c));
        if Pieces::can_write(c) && (cat.slug != "announcements" || c.viewer.admin) {
            out.push(
                el("details")
                    .attr("data-forum-new-topic", "")
                    .class("mb-4 rounded-card border border-line bg-surface p-4 shadow-card")
                    .child(
                        el("summary")
                            .class("cursor-pointer text-sm font-medium text-ink")
                            .text(&Words::t(m, "forum.newTopic")),
                    )
                    .child(
                        Pieces::form(&format!("{base}/topics"))
                            .class("mt-3")
                            .child(
                                ui::field()
                                    .child(ui::field_label(
                                        "topic-title",
                                        &Words::t(m, "forum.field.title"),
                                    ))
                                    .child(
                                        ui::input("topic-title", "title", "")
                                            .attr("required", "")
                                            .attr("maxlength", "200"),
                                    ),
                            )
                            .child(
                                ui::field()
                                    .child(ui::field_label(
                                        "topic-body",
                                        &Words::t(m, "forum.field.body"),
                                    ))
                                    .child(
                                        Pieces::textarea("topic-body", "body", "", 6)
                                            .attr("required", ""),
                                    )
                                    .child(ui::field_description(&Words::t(m, "forum.markdown"))),
                            )
                            .child(
                                el("div").child(
                                    ui::button(Variant::Primary, Size::Sm)
                                        .text(&Words::t(m, "forum.post")),
                                ),
                            ),
                    ),
            );
        }
        out.push(Views::topic_rows(m, topics, false));
        out.push(Views::pager(m, &base, page, more));
        el("div").attr("data-forum", "category").child(out).into()
    }
}
