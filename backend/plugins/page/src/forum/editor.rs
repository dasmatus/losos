use super::*;

/// Writing a blog post, or changing one (`slug` given).
#[must_use]
pub fn editor(m: &Messages, c: &Context<'_>, name: &str, a: Option<&ArticleView>) -> Html {
    let base = blog_href(name);
    let action = match a {
        Some(a) => format!("{}/edit", article_href(name, &a.slug)),
        None => format!("{base}/new"),
    };
    let title_key = if a.is_some() {
        "blog.editTitle"
    } else {
        "blog.write"
    };
    let mut out = crumbs(&[
        (&t(m, "blog.title"), Some(format!("{}/", Site::Blog))),
        (name, Some(base.clone())),
        (&t(m, title_key), None),
    ]);
    out.push(ui::pane_header(
        &t(m, title_key),
        &t(m, "blog.editorSummary"),
    ));
    out.push(notices(m, c));
    out.push(
        form(&action)
            .attr("data-blog-editor", "")
            .class("rounded-card border border-line bg-surface p-5 shadow-card")
            .child(
                ui::field()
                    .child(ui::field_label("article-title", &t(m, "forum.field.title")))
                    .child(
                        ui::input("article-title", "title", a.map_or("", |a| a.title.as_str()))
                            .attr("required", "")
                            .attr("maxlength", "200"),
                    ),
            )
            .child(
                ui::field()
                    .child(ui::field_label("article-slug", &t(m, "blog.field.slug")))
                    .child(
                        ui::input("article-slug", "slug", a.map_or("", |a| a.slug.as_str()))
                            .attr("pattern", "[a-z0-9]+(-[a-z0-9]+)*")
                            .attr("maxlength", "64")
                            .flag("readonly", a.is_some()),
                    )
                    .child(ui::field_description(&t(m, "blog.field.slugHint"))),
            )
            .child(
                ui::field()
                    .child(ui::field_label(
                        "article-summary",
                        &t(m, "blog.field.summary"),
                    ))
                    .child(
                        ui::input(
                            "article-summary",
                            "summary",
                            a.map_or("", |a| a.summary.as_str()),
                        )
                        .attr("maxlength", "500"),
                    ),
            )
            .child(
                ui::field()
                    .child(ui::field_label("article-body", &t(m, "forum.field.body")))
                    .child(
                        textarea(
                            "article-body",
                            "body",
                            a.map_or("", |a| a.body.as_str()),
                            16,
                        )
                        .attr("required", "")
                        .class("font-mono text-[13px]"),
                    )
                    .child(ui::field_description(&t(m, "blog.mdx"))),
            )
            .child(
                el("div").child(ui::button(Variant::Primary, Size::Sm).text(&t(
                    m,
                    if a.is_some() {
                        "forum.save"
                    } else {
                        "blog.publish"
                    },
                ))),
            ),
    );
    el("div").attr("data-forum", "editor").child(out).into()
}

/// A page that is not there, or that this person may not see.
#[must_use]
pub fn missing(m: &Messages, c: &Context<'_>) -> Html {
    let mut out = notices(m, c);
    out.push(ui::empty(
        icons::SEARCH_01,
        &t(m, "forum.missing.title"),
        &t(m, "forum.missing.body"),
    ));
    out.push(
        el("p").class("mt-4 text-center").child(
            ui::link_button(&format!("{}/", Site::Forum), Variant::Secondary, Size::Sm)
                .text(&t(m, "forum.title")),
        ),
    );
    el("div").attr("data-forum", "missing").child(out).into()
}
