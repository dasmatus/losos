use super::*;

/// Everyone with a blog: (name, label, posts, when last).
#[must_use]
pub fn blogs(m: &Messages, c: &Context<'_>, people: &[(String, String, i64, String)]) -> Html {
    let mut out = ui::pane_header(&t(m, "blog.title"), &t(m, "blog.summary"));
    out.push(tabs(m, c, &format!("{}/", Site::Blog)));
    out.push(notices(m, c));
    if let Some(name) = &c.viewer.name {
        if c.closed.is_none() {
            out.push(
                el("p").class("mb-4").child(
                    ui::link_button(
                        &format!("{}/new", blog_href(name)),
                        Variant::Primary,
                        Size::Sm,
                    )
                    .attr("data-blog-write", "")
                    .child(ui::icon(icons::PENCIL_EDIT_02, 16, ""))
                    .text(&t(m, "blog.write")),
                ),
            );
        }
    }
    if people.is_empty() {
        out.push(ui::empty(
            icons::PENCIL_EDIT_02,
            &t(m, "blog.none"),
            &t(m, "blog.noneBody"),
        ));
    } else {
        out.push(
            ui::group()
                .attr("data-blogs", "")
                .children(people.iter().map(|(name, label, n, when)| {
                    ui::row()
                        .child(
                            el("div")
                                .class("min-w-0 flex-1")
                                .child(
                                    el("a")
                                        .attr("href", &blog_href(name))
                                        .class("text-sm font-medium text-ink hover:text-accent")
                                        .text(label),
                                )
                                .child(el("p").class("text-[12.5px] text-muted").text(&format!(
                                    "{} · {when}",
                                    count(m, "blog.count.posts", *n)
                                ))),
                        )
                        .child(ui::row_value(&format!("@{name}")))
                })),
        );
    }
    el("div").attr("data-forum", "blogs").child(out).into()
}

/// One person's blog, newest post first. `handle` is how the fediverse
/// follows it, when the box has a public name.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn blog(
    m: &Messages,
    c: &Context<'_>,
    name: &str,
    label: &str,
    articles: &[ArticleView],
    handle: Option<&str>,
    page: usize,
    more: bool,
) -> Html {
    let base = blog_href(name);
    let mut out = crumbs(&[
        (&t(m, "blog.title"), Some(format!("{}/", Site::Blog))),
        (label, None),
    ]);
    out.push(ui::pane_header(
        label,
        &m.tv("blog.of", &[("name", label.into())]),
    ));
    let mut meta =
        el("p").class("-mt-2 mb-4 flex flex-wrap items-center gap-2 text-[12.5px] text-muted");
    if let Some(handle) = handle {
        meta = meta
            .child(ui::badge(ui::Tone::Outline, &t(m, "blog.follow")))
            .child(
                el("code")
                    .attr("data-blog-handle", "")
                    .class("text-ink")
                    .text(handle),
            );
    }
    meta = meta.child(link(&format!("{base}/feed.xml"), &t(m, "blog.feed")));
    out.push(meta);
    out.push(notices(m, c));
    if c.viewer.is(name) && c.closed.is_none() {
        out.push(
            el("p").class("mb-4").child(
                ui::link_button(&format!("{base}/new"), Variant::Primary, Size::Sm)
                    .attr("data-blog-write", "")
                    .child(ui::icon(icons::PENCIL_EDIT_02, 16, ""))
                    .text(&t(m, "blog.write")),
            ),
        );
    }
    if articles.is_empty() {
        out.push(ui::empty(
            icons::PENCIL_EDIT_02,
            &t(m, "blog.empty"),
            &t(m, "blog.emptyBody"),
        ));
    }
    for a in articles {
        out.push(
            el("article")
                .attr("data-article", &a.slug)
                .class("mb-3 rounded-card border border-line bg-surface p-5 shadow-card")
                .child(
                    el("h2")
                        .class("text-[17px] leading-tight font-semibold tracking-tight")
                        .child(
                            el("a")
                                .attr("href", &article_href(name, &a.slug))
                                .class("hover:text-accent")
                                .text(&a.title),
                        ),
                )
                .child(
                    el("p")
                        .class("mt-1 text-[12.5px] text-muted")
                        .child(el("time").text(&a.when)),
                )
                .child(
                    (!a.summary.is_empty()).then(|| {
                        Html::from(el("p").class("mt-2 text-sm text-ink").text(&a.summary))
                    }),
                ),
        );
    }
    out.push(pager(m, &base, page, more));
    el("div").attr("data-forum", "blog").child(out).into()
}
