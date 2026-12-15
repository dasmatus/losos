use super::*;

/// A blog post with its conversation from the Forum under it.
#[must_use]
pub fn article(
    m: &Messages,
    c: &Context<'_>,
    a: &ArticleView,
    comments: &[PostView],
    topic: Option<i64>,
) -> Html {
    let mut out = crumbs(&[
        (&t(m, "blog.title"), Some(format!("{}/", Site::Blog))),
        (&a.author_label, Some(blog_href(&a.author))),
        (&a.title, None),
    ]);
    out.push(notices(m, c));
    let mut meta = el("p")
        .class("mt-1 mb-5 text-[12.5px] text-muted")
        .text(&format!("{} · ", a.author_label))
        .child(el("time").text(&a.when));
    if let Some(updated) = &a.updated {
        meta = meta.text(&format!(
            " · {}",
            m.tv("blog.updated", &[("when", updated.clone().into())])
        ));
    }
    let mut post = el("article")
        .attr("data-article", &a.slug)
        .class("rounded-card border border-line bg-surface p-6 shadow-card")
        .child(
            el("h1")
                .class("text-[24px] leading-tight font-semibold tracking-tight")
                .text(&a.title),
        )
        .child(meta)
        .child(body(&a.html));
    if (c.viewer.is(&a.author) || c.viewer.admin) && c.closed.is_none() {
        let base = article_href(&a.author, &a.slug);
        post = post.child(
            el("div")
                .class("mt-5 flex flex-wrap gap-2 border-t border-hair pt-4")
                .child(c.viewer.is(&a.author).then(|| {
                    Html::from(
                        ui::link_button(&format!("{base}/edit"), Variant::Secondary, Size::Sm)
                            .text(&t(m, "forum.edit")),
                    )
                }))
                .child(
                    el("form")
                        .attr("method", "post")
                        .attr("action", &format!("{base}/delete"))
                        .child(ui::button(Variant::Ghost, Size::Sm).text(&t(m, "blog.unpublish"))),
                ),
        );
    }
    out.push(post);
    out.push(
        el("h2")
            .id("comments")
            .class("mt-8 mb-3 text-[15px] font-semibold tracking-tight")
            .text(&count(
                m,
                "blog.count.comments",
                i64::try_from(comments.len()).unwrap_or(0),
            )),
    );
    if let Some(id) = topic {
        out.push(
            el("p")
                .class("-mt-2 mb-3 text-[12.5px] text-muted")
                .child(link(&topic_href(id), &t(m, "blog.inForum"))),
        );
    }
    let action_base = topic.map(topic_href).unwrap_or_default();
    out.push(
        el("div")
            .attr("data-comments", "")
            .class("flex flex-col gap-3")
            .children(comments.iter().map(|p| post_card(m, c, p, &action_base))),
    );
    if can_write(c) {
        out.push(reply_form(
            m,
            &format!("{}/comments", article_href(&a.author, &a.slug)),
            "blog.comment",
        ));
    }
    el("div").attr("data-forum", "article").child(out).into()
}
