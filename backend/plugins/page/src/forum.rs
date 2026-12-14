//! LosOS Forum and the blogs, drawn on the box (the `losos-forum` service,
//! backend/src/forum/) in the admin UI's own markup, like the pages without
//! JavaScript: one set of pages for every browser, script or not, for the
//! people of the box and for whoever reads it through an edge, and for
//! search engines, which find every topic and post at its own address.
//!
//! Everything a person writes arrives here already rendered and sanitized
//! by losos-mdx (`html` fields); everything else is text and escaped.
//! Forms post back to the same service; a channel's page also loads
//! `/forum/live.js`, which only fetches the newer messages this module
//! draws as a fragment, and the page works the same without it.

use crate::html::{el, El, Html};
use crate::i18n::{Messages, Var};
use crate::icons;
use crate::ui::{self, Size, Variant};

pub const FORUM: &str = "/forum";
pub const BLOG: &str = "/blog";

/// Who is looking: a name when LosOS Login knows them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Viewer {
    pub name: Option<String>,
    pub admin: bool,
}

impl Viewer {
    #[must_use]
    pub fn signed_in(&self) -> bool {
        self.name.is_some()
    }
    #[must_use]
    pub fn is(&self, name: &str) -> bool {
        self.name.as_deref() == Some(name)
    }
}

/// What the page around the forum needs to say.
#[derive(Debug, Clone, Default)]
pub struct Context<'a> {
    pub viewer: Viewer,
    /// Why nobody can write now (the gate is closed), as a sentence.
    pub closed: Option<&'a str>,
    /// Where LosOS Login signs a visitor in and returns them here.
    pub sign_in: Option<String>,
    /// A message to show once: what the last form did, or why it did not.
    pub flash: Option<(&'a str, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct CategoryView {
    pub slug: String,
    pub name: String,
    pub description: String,
    /// `topics` or `channel`.
    pub kind: String,
    pub topics: i64,
    pub posts: i64,
    /// The newest post: (topic id, its title, who, when).
    pub last: Option<(i64, String, String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct TopicView {
    pub id: i64,
    pub category: String,
    pub category_name: String,
    pub title: String,
    pub author: String,
    pub when: String,
    pub replies: i64,
    pub pinned: bool,
    pub locked: bool,
    /// Where the thing it is the conversation under lives (a blog post).
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PostView {
    pub id: i64,
    pub author: String,
    pub author_label: String,
    /// Sanitized HTML.
    pub html: String,
    /// The words as written, for the edit form.
    pub body: String,
    pub when: String,
    pub edited: bool,
    /// From another server: shown with its handle, never editable here.
    pub remote: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ArticleView {
    pub author: String,
    pub author_label: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub html: String,
    pub body: String,
    pub when: String,
    pub updated: Option<String>,
}

fn t(m: &Messages, key: &str) -> String {
    m.t(key)
}

fn link(href: &str, text: &str) -> El {
    el("a")
        .attr("href", href)
        .class("text-ink underline-offset-4 hover:text-accent hover:underline")
        .text(text)
}

/// A count with its noun in the right form: "1 topic", "3 posts".
fn count(m: &Messages, key: &str, n: i64) -> String {
    m.tv(key, &[("count", Var::Number(n))])
}

#[must_use]
pub fn topic_href(id: i64) -> String {
    format!("{FORUM}/t/{id}")
}

#[must_use]
pub fn category_href(slug: &str) -> String {
    format!("{FORUM}/c/{slug}")
}

#[must_use]
pub fn blog_href(name: &str) -> String {
    format!("{BLOG}/{name}")
}

#[must_use]
pub fn article_href(name: &str, slug: &str) -> String {
    format!("{BLOG}/{name}/{slug}")
}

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

fn form(action: &str) -> El {
    el("form")
        .attr("method", "post")
        .attr("action", action)
        .class("flex flex-col gap-3")
}

/// The words of a post or an article, in the look pages give MDX text.
fn body(html: &str) -> Html {
    el("div")
        .class("mdx-document mdx-page-text min-w-0 break-words")
        .child(Html::trusted(html))
        .into()
}

/// Breadcrumbs: Forum › Category › …
fn crumbs(parts: &[(&str, Option<String>)]) -> Html {
    let mut nav = el("nav")
        .attr("aria-label", "breadcrumb")
        .class("mb-2 flex flex-wrap items-center gap-1.5 text-[12.5px] text-muted");
    for (i, (label, href)) in parts.iter().enumerate() {
        if i > 0 {
            nav = nav.child(el("span").attr("aria-hidden", "true").text("›"));
        }
        nav = nav.child(match href {
            Some(h) => link(h, label),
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
                Some(&t(m, "forum.closed.title")),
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
                            .text(&t(m, "forum.signIn")),
                    )
                    .child(el("span").class("ml-2").text(&t(m, "forum.signInWhy"))),
            );
        }
    }
    out
}

fn can_write(c: &Context<'_>) -> bool {
    c.viewer.signed_in() && c.closed.is_none()
}

fn tabs(m: &Messages, here: &str) -> Html {
    let tab = |href: &str, key: &str| {
        el("a")
            .attr("href", href)
            .attr_opt("aria-current", (href == here).then_some("page"))
            .class("rounded-control px-3 py-1.5 text-[13px] font-medium text-muted transition-colors hover:bg-sunk hover:text-ink aria-[current=page]:bg-accent-wash aria-[current=page]:text-accent")
            .text(&t(m, key))
    };
    el("nav")
        .class("mb-4 flex flex-wrap gap-1")
        .child(tab(&format!("{FORUM}/"), "forum.tab.categories"))
        .child(tab(&format!("{FORUM}/latest"), "forum.tab.latest"))
        .child(tab(&format!("{BLOG}/"), "forum.tab.blogs"))
        .into()
}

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
    out.push(tabs(m, &format!("{FORUM}/")));
    out.push(notices(m, c));
    out.push(rows);
    if c.viewer.admin && c.closed.is_none() {
        out.push(new_category(m));
    }
    el("div").attr("data-forum", "index").child(out).into()
}

fn new_category(m: &Messages) -> Html {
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
            form(&format!("{FORUM}/categories"))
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

// ── Topic lists ─────────────────────────────────────────────────────────

fn topic_rows(m: &Messages, topics: &[TopicView], show_category: bool) -> Html {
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

fn pager(m: &Messages, base: &str, page: usize, more: bool) -> Html {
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
    let base = format!("{FORUM}/latest");
    let mut out = ui::pane_header(&t(m, "forum.latest"), &t(m, "forum.latestSummary"));
    out.push(tabs(m, &base));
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
        (&t(m, "forum.title"), Some(format!("{FORUM}/"))),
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

// ── A topic ─────────────────────────────────────────────────────────────

fn post_card(m: &Messages, c: &Context<'_>, p: &PostView, action_base: &str) -> Html {
    let mine = c.viewer.is(&p.author);
    let may_change = (mine || c.viewer.admin) && c.closed.is_none();
    let mut head = el("div")
        .class("mb-2 flex flex-wrap items-center gap-2 text-[12.5px] text-muted")
        .child(
            el("span")
                .class("flex size-6 items-center justify-center rounded-full bg-accent-wash text-[12px] font-semibold text-accent")
                .attr("aria-hidden", "true")
                .text(&p.author_label.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default()),
        )
        .child(el("span").class("font-medium text-ink").text(&p.author_label))
        .child(el("a").attr("href", &format!("#p{}", p.id)).class("hover:text-accent").child(el("time").text(&p.when)));
    if p.edited {
        head = head.child(el("span").text(&t(m, "forum.edited")));
    }
    if p.remote {
        head = head.child(ui::badge(ui::Tone::Outline, &t(m, "forum.fediverse")));
    }
    let mut card = el("article")
        .id(&format!("p{}", p.id))
        .attr("data-post", &p.id.to_string())
        .class("scroll-mt-20 rounded-card border border-line bg-surface p-4 shadow-card")
        .child(head)
        .child(body(&p.html));
    if may_change {
        let mut tools = el("div").class("mt-3 flex flex-wrap gap-2 border-t border-hair pt-3");
        if !p.remote && mine {
            tools = tools.child(
                el("details")
                    .class("w-full")
                    .child(
                        el("summary")
                            .class("cursor-pointer text-[12.5px] text-muted hover:text-ink")
                            .text(&t(m, "forum.edit")),
                    )
                    .child(
                        form(&format!("{action_base}/posts/{}/edit", p.id))
                            .class("mt-2")
                            .child(
                                textarea(&format!("edit-{}", p.id), "body", &p.body, 5)
                                    .attr("required", ""),
                            )
                            .child(el("div").child(
                                ui::button(Variant::Secondary, Size::Sm).text(&t(m, "forum.save")),
                            )),
                    ),
            );
        }
        tools = tools.child(
            el("form")
                .attr("method", "post")
                .attr("action", &format!("{action_base}/posts/{}/delete", p.id))
                .child(ui::button(Variant::Ghost, Size::Xs).text(&t(m, "forum.delete"))),
        );
        card = card.child(tools);
    }
    card.into()
}

fn reply_form(m: &Messages, action: &str, key: &str) -> Html {
    form(action)
        .attr("data-forum-reply", "")
        .class("mt-4 rounded-card border border-line bg-surface p-4 shadow-card")
        .child(
            ui::field()
                .child(ui::field_label("reply-body", &t(m, key)))
                .child(textarea("reply-body", "body", "", 4).attr("required", ""))
                .child(ui::field_description(&t(m, "forum.markdown"))),
        )
        .child(el("div").child(ui::button(Variant::Primary, Size::Sm).text(&t(m, "forum.post"))))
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
    let base = topic_href(topic.id);
    let mut out = crumbs(&[
        (&t(m, "forum.title"), Some(format!("{FORUM}/"))),
        (&topic.category_name, Some(category_href(&topic.category))),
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
        title = title.child(ui::badge(ui::Tone::Local, &t(m, "forum.pinned")));
    }
    if topic.locked {
        title = title.child(ui::badge(ui::Tone::Neutral, &t(m, "forum.locked")));
    }
    out.push(title);
    if let Some(url) = &topic.url {
        out.push(
            el("p")
                .class("-mt-2 mb-4 text-[13px] text-muted")
                .text(&format!("{} ", t(m, "forum.under")))
                .child(link(url, url)),
        );
    }
    out.push(notices(m, c));
    if c.viewer.admin && c.closed.is_none() {
        let toggle = |field: &str, on: bool, key: &str| {
            el("form")
                .attr("method", "post")
                .attr("action", &format!("{base}/moderate"))
                .child(ui::hidden(field, if on { "0" } else { "1" }))
                .child(ui::button(Variant::Secondary, Size::Xs).text(&t(m, key)))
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
            .children(posts.iter().map(|p| post_card(m, c, p, &base))),
    );
    out.push(pager(m, &base, page, more));
    if can_write(c) && (!topic.locked || c.viewer.admin) && !more {
        out.push(reply_form(m, &format!("{base}/replies"), "forum.reply"));
    } else if topic.locked {
        out.push(
            el("p")
                .class("mt-4 text-[13px] text-muted")
                .text(&t(m, "forum.lockedNote")),
        );
    }
    el("div").attr("data-forum", "topic").child(out).into()
}

// ── A channel ───────────────────────────────────────────────────────────

/// One message of a channel, the piece live.js adds.
#[must_use]
pub fn message(c: &Context<'_>, p: &PostView, channel: &str) -> Html {
    let may_delete = (c.viewer.is(&p.author) || c.viewer.admin) && c.closed.is_none();
    el("li")
        .id(&format!("p{}", p.id))
        .attr("data-message", &p.id.to_string())
        .class("group flex gap-3 rounded-control px-2 py-1.5 hover:bg-sunk")
        .child(
            el("span")
                .class("mt-0.5 flex size-7 shrink-0 items-center justify-center rounded-full bg-accent-wash text-[12px] font-semibold text-accent")
                .attr("aria-hidden", "true")
                .text(&p.author_label.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default()),
        )
        .child(
            el("div")
                .class("min-w-0 flex-1")
                .child(
                    el("p")
                        .class("flex items-baseline gap-2 text-[12.5px]")
                        .child(el("span").class("font-medium text-ink").text(&p.author_label))
                        .child(el("time").class("text-faint").text(&p.when)),
                )
                .child(body(&p.html)),
        )
        .child(may_delete.then(|| {
            Html::from(
                el("form")
                    .attr("method", "post")
                    .attr("action", &format!("{}/posts/{}/delete", category_href(channel), p.id))
                    .class("opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100")
                    .child(ui::button(Variant::Ghost, Size::IconXs).attr("aria-label", "×").child(ui::icon(icons::CANCEL_01, 14, ""))),
            )
        }))
        .into()
}

#[must_use]
pub fn channel(m: &Messages, c: &Context<'_>, cat: &CategoryView, messages: &[PostView]) -> Html {
    let base = category_href(&cat.slug);
    let mut out = crumbs(&[
        (&t(m, "forum.title"), Some(format!("{FORUM}/"))),
        (&cat.name, None),
    ]);
    out.push(ui::pane_header(
        &format!("# {}", cat.name),
        &cat.description,
    ));
    out.push(notices(m, c));
    let last = messages.last().map_or(0, |p| p.id);
    let list = el("ol")
        .attr("data-forum-messages", &base)
        .attr("data-after", &last.to_string())
        .attr("aria-live", "polite")
        .class("flex flex-col gap-0.5 rounded-card border border-line bg-surface p-2 shadow-card")
        .children(messages.iter().map(|p| message(c, p, &cat.slug)));
    out.push(if messages.is_empty() {
        Html::from(ui::empty(
            icons::BUBBLE_CHAT,
            &t(m, "forum.channel.empty"),
            &t(m, "forum.channel.emptyBody"),
        ))
        .with(list.class("hidden"))
    } else {
        list.into()
    });
    if can_write(c) {
        out.push(
            el("form")
                .attr("method", "post")
                .attr("action", &format!("{base}/messages"))
                .attr("data-forum-say", "")
                .class("sticky bottom-[calc(var(--bottom-nav,0px)+0.75rem)] mt-3 flex items-end gap-2 rounded-card border border-line bg-surface p-2 shadow-card")
                .child(
                    textarea("say", "body", "", 1)
                        .attr("required", "")
                        .attr("aria-label", &t(m, "forum.channel.say"))
                        .attr("placeholder", &m.tv("forum.channel.placeholder", &[("name", cat.name.clone().into())]))
                        .class("min-h-9 resize-none"),
                )
                .child(ui::button(Variant::Primary, Size::Sm).text(&t(m, "forum.send"))),
        );
    }
    // Newer messages without a reload, where scripts run.
    out.push(
        el("script")
            .attr("src", &format!("{FORUM}/live.js"))
            .attr("defer", ""),
    );
    el("div").attr("data-forum", "channel").child(out).into()
}

// ── The blogs ───────────────────────────────────────────────────────────

/// Everyone with a blog: (name, label, posts, when last).
#[must_use]
pub fn blogs(m: &Messages, c: &Context<'_>, people: &[(String, String, i64, String)]) -> Html {
    let mut out = ui::pane_header(&t(m, "blog.title"), &t(m, "blog.summary"));
    out.push(tabs(m, &format!("{BLOG}/")));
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
        (&t(m, "blog.title"), Some(format!("{BLOG}/"))),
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
        (&t(m, "blog.title"), Some(format!("{BLOG}/"))),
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
        (&t(m, "blog.title"), Some(format!("{BLOG}/"))),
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
            ui::link_button(&format!("{FORUM}/"), Variant::Secondary, Size::Sm)
                .text(&t(m, "forum.title")),
        ),
    );
    el("div").attr("data-forum", "missing").child(out).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Locale;

    fn m() -> Messages {
        Messages::from_pairs(Locale::En, &[])
    }

    #[test]
    fn visitors_read_but_get_no_forms() {
        let c = Context {
            sign_in: Some("/auth/".into()),
            ..Context::default()
        };
        let t = TopicView {
            id: 3,
            title: "Hi <b>".into(),
            category: "general".into(),
            ..TopicView::default()
        };
        let posts = [PostView {
            id: 9,
            author: "eva".into(),
            author_label: "Eva".into(),
            html: "<p>x</p>".into(),
            ..PostView::default()
        }];
        let html = topic(&m(), &c, &t, &posts, 0, false).into_string();
        assert!(html.contains("Hi &lt;b&gt;"), "titles are text");
        assert!(html.contains("<p>x</p>"), "bodies are the sanitized HTML");
        assert!(!html.contains("<form"), "{html}");
        assert!(html.contains("data-forum-sign-in"));
    }

    #[test]
    fn the_author_and_admins_get_their_tools() {
        let t = TopicView {
            id: 3,
            ..TopicView::default()
        };
        let posts = [PostView {
            id: 9,
            author: "eva".into(),
            ..PostView::default()
        }];
        let eva = Context {
            viewer: Viewer {
                name: Some("eva".into()),
                admin: false,
            },
            ..Context::default()
        };
        let html = topic(&m(), &eva, &t, &posts, 0, false).into_string();
        assert!(html.contains("/forum/t/3/posts/9/edit") && html.contains("/forum/t/3/replies"));
        assert!(!html.contains("data-forum-moderate"));
        let admin = Context {
            viewer: Viewer {
                name: Some("jan".into()),
                admin: true,
            },
            ..Context::default()
        };
        let html = topic(&m(), &admin, &t, &posts, 0, false).into_string();
        assert!(html.contains("data-forum-moderate") && html.contains("/forum/t/3/posts/9/delete"));
        assert!(
            !html.contains("/posts/9/edit"),
            "admins remove, they do not rewrite"
        );
    }

    #[test]
    fn a_closed_gate_takes_the_forms_away() {
        let c = Context {
            viewer: Viewer {
                name: Some("eva".into()),
                admin: true,
            },
            closed: Some("needs an edge"),
            ..Context::default()
        };
        let cat = CategoryView {
            slug: "lounge".into(),
            kind: "channel".into(),
            ..CategoryView::default()
        };
        let html = channel(&m(), &c, &cat, &[]).into_string();
        assert!(
            html.contains("needs an edge") && !html.contains("<form"),
            "{html}"
        );
    }
}
