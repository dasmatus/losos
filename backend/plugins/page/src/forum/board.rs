use super::*;

// ── The board: categories ───────────────────────────────────────────────

#[must_use]
pub fn index(m: &Messages, c: &Context<'_>, categories: &[CategoryView]) -> Html {
    let mut rows = ui::group().attr("data-forum-categories", "");
    for cat in categories {
        let glyph = if cat.kind == "channel" {
            icons::BUBBLE_CHAT
        } else {
            icons::USER_MULTIPLE
        };
        let stats = if cat.kind == "channel" {
            count(m, "forum.count.messages", cat.posts)
        } else {
            format!(
                "{} · {}",
                count(m, "forum.count.topics", cat.topics),
                count(m, "forum.count.posts", cat.posts)
            )
        };
        let last = cat.last.as_ref().map(|(id, title, who, when)| {
            Html::from(
                el("p")
                    .class("mt-0.5 truncate text-[12.5px] text-muted")
                    .text(&format!("{} ", t(m, "forum.last")))
                    .child(link(&topic_href(*id), title))
                    .text(&format!(" · {who} · {when}")),
            )
        });
        rows = rows.child(
            ui::row()
                .attr("data-category", &cat.slug)
                .child(
                    el("div")
                        .class("flex min-w-0 flex-1 items-start gap-3")
                        .child(
                            el("span")
                                .class("mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-control bg-accent-wash text-accent")
                                .child(ui::icon(glyph, 18, "")),
                        )
                        .child(
                            el("div")
                                .class("min-w-0 flex-1")
                                .child(
                                    el("a")
                                        .attr("href", &category_href(&cat.slug))
                                        .class("text-sm font-medium text-ink hover:text-accent")
                                        .text(&cat.name),
                                )
                                .child(el("p").class("text-[12.5px] leading-snug text-muted").text(&cat.description))
                                .child(last),
                        ),
                )
                .child(ui::row_value(&stats)),
        );
    }
    let mut out = ui::pane_header(&t(m, "forum.title"), &t(m, "forum.summary"));
    out.push(tabs(m, c, &format!("{}/", Site::Forum)));
    out.push(notices(m, c));
    out.push(rows);
    if c.viewer.admin && c.closed.is_none() {
        out.push(new_category(m));
    }
    el("div").attr("data-forum", "index").child(out).into()
}

pub(super) fn new_category(m: &Messages) -> Html {
    let kinds = [
        ("topics".to_string(), t(m, "forum.kind.topics")),
        ("channel".to_string(), t(m, "forum.kind.channel")),
    ];
    el("details")
        .class("mt-4 rounded-card border border-line bg-surface p-4 shadow-card")
        .child(
            el("summary")
                .class("cursor-pointer text-sm font-medium text-ink")
                .text(&t(m, "forum.newCategory")),
        )
        .child(
            form(&format!("{}/categories", Site::Forum))
                .class("mt-3")
                .child(
                    ui::field()
                        .child(ui::field_label("cat-name", &t(m, "forum.field.name")))
                        .child(
                            ui::input("cat-name", "name", "")
                                .attr("required", "")
                                .attr("maxlength", "200"),
                        ),
                )
                .child(
                    ui::field()
                        .child(ui::field_label("cat-slug", &t(m, "forum.field.slug")))
                        .child(
                            ui::input("cat-slug", "slug", "")
                                .attr("required", "")
                                .attr("pattern", "[a-z0-9]+(-[a-z0-9]+)*")
                                .attr("maxlength", "64"),
                        )
                        .child(ui::field_description(&t(m, "forum.field.slugHint"))),
                )
                .child(
                    ui::field()
                        .child(ui::field_label(
                            "cat-description",
                            &t(m, "forum.field.description"),
                        ))
                        .child(
                            ui::input("cat-description", "description", "")
                                .attr("maxlength", "500"),
                        ),
                )
                .child(
                    ui::field()
                        .child(ui::field_label("cat-kind", &t(m, "forum.field.kind")))
                        .child(ui::native_select("cat-kind", "kind", &kinds, "topics")),
                )
                .child(
                    el("div")
                        .child(ui::button(Variant::Primary, Size::Sm).text(&t(m, "forum.create"))),
                ),
        )
        .into()
}
