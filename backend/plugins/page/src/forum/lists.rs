use super::*;

// ── Topic lists ─────────────────────────────────────────────────────────

pub(super) fn topic_rows(m: &Messages, topics: &[TopicView], show_category: bool) -> Html {
    if topics.is_empty() {
        return ui::empty(
            icons::USER_MULTIPLE,
            &t(m, "forum.empty.title"),
            &t(m, "forum.empty.body"),
        )
        .into();
    }
    let mut rows = ui::group().attr("data-forum-topics", "");
    for topic in topics {
        let mut marks = el("span").class("inline-flex gap-1.5");
        if topic.pinned {
            marks = marks.child(ui::badge(ui::Tone::Local, &t(m, "forum.pinned")));
        }
        if topic.locked {
            marks = marks.child(ui::badge(ui::Tone::Neutral, &t(m, "forum.locked")));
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
                                        .attr("href", &topic_href(topic.id))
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
                .child(ui::row_value(&count(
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
        Html::from(ui::link_button(&prev, Variant::Secondary, Size::Sm).text(&t(m, "forum.newer")))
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
            .text(&t(m, "forum.older")),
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
    let mut out = ui::pane_header(&t(m, "forum.latest"), &t(m, "forum.latestSummary"));
    out.push(tabs(m, c, &base));
    out.push(notices(m, c));
    out.push(topic_rows(m, topics, true));
    out.push(pager(m, &base, page, more));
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
    let base = category_href(&cat.slug);
    let mut out = crumbs(&[
        (&t(m, "forum.title"), Some(format!("{}/", Site::Forum))),
        (&cat.name, None),
    ]);
    out.push(ui::pane_header(&cat.name, &cat.description));
    out.push(notices(m, c));
    if can_write(c) && (cat.slug != "announcements" || c.viewer.admin) {
        out.push(
            el("details")
                .attr("data-forum-new-topic", "")
                .class("mb-4 rounded-card border border-line bg-surface p-4 shadow-card")
                .child(
                    el("summary")
                        .class("cursor-pointer text-sm font-medium text-ink")
                        .text(&t(m, "forum.newTopic")),
                )
                .child(
                    form(&format!("{base}/topics"))
                        .class("mt-3")
                        .child(
                            ui::field()
                                .child(ui::field_label("topic-title", &t(m, "forum.field.title")))
                                .child(
                                    ui::input("topic-title", "title", "")
                                        .attr("required", "")
                                        .attr("maxlength", "200"),
                                ),
                        )
                        .child(
                            ui::field()
                                .child(ui::field_label("topic-body", &t(m, "forum.field.body")))
                                .child(textarea("topic-body", "body", "", 6).attr("required", ""))
                                .child(ui::field_description(&t(m, "forum.markdown"))),
                        )
                        .child(el("div").child(
                            ui::button(Variant::Primary, Size::Sm).text(&t(m, "forum.post")),
                        )),
                ),
        );
    }
    out.push(topic_rows(m, topics, false));
    out.push(pager(m, &base, page, more));
    el("div").attr("data-forum", "category").child(out).into()
}
