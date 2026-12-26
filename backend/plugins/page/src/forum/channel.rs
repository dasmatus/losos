use super::{
    el, icons, ui, CategoryView, Context, Html, Links, Messages, Pieces, PostView, Site, Size,
    Variant, Views, Words,
};
use alloc::format;
use alloc::string::{String, ToString};

// ── The blogs ───────────────────────────────────────────────────────────

impl Views {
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
                    .text(&p.author_label.chars().find(|c| c.is_alphanumeric()).map_or_default(|c| c.to_uppercase().collect::<String>())),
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
                    .child(Pieces::body(&p.html)),
            )
            .child(may_delete.then(|| {
                Html::from(
                    el("form")
                        .attr("method", "post")
                        .attr("action", &format!("{}/posts/{}/delete", Links::category(channel), p.id))
                        .class("opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100")
                        .child(ui::button(Variant::Ghost, Size::IconXs).attr("aria-label", "×").child(ui::icon(icons::CANCEL_01, 14, ""))),
                )
            }))
            .into()
    }

    #[must_use]
    pub fn channel(
        m: &Messages,
        c: &Context<'_>,
        cat: &CategoryView,
        messages: &[PostView],
    ) -> Html {
        let base = Links::category(&cat.slug);
        let mut out = Pieces::crumbs(&[
            (
                &Words::t(m, "forum.title"),
                Some(format!("{}/", Site::Forum)),
            ),
            (&cat.name, None),
        ]);
        out.push(ui::pane_header(
            &format!("# {}", cat.name),
            &cat.description,
        ));
        out.push(Pieces::notices(m, c));
        let newest = messages.last().map_or(0, |p| p.id);
        let list = el("ol")
            .attr("data-forum-messages", &base)
            .attr("data-after", &newest.to_string())
            .attr("aria-live", "polite")
            .class(
                "flex flex-col gap-0.5 rounded-card border border-line bg-surface p-2 shadow-card",
            )
            .children(messages.iter().map(|p| Views::message(c, p, &cat.slug)));
        out.push(if messages.is_empty() {
            Html::from(ui::empty(
                icons::BUBBLE_CHAT,
                &Words::t(m, "forum.channel.empty"),
                &Words::t(m, "forum.channel.emptyBody"),
            ))
            .with(list.class("hidden"))
        } else {
            list.into()
        });
        if Pieces::can_write(c) {
            out.push(
                el("form")
                    .attr("method", "post")
                    .attr("action", &format!("{base}/messages"))
                    .attr("data-forum-say", "")
                    .class("sticky bottom-[calc(var(--bottom-nav,0px)+0.75rem)] mt-3 flex items-end gap-2 rounded-card border border-line bg-surface p-2 shadow-card")
                    .child(
                        Pieces::textarea("say", "body", "", 1)
                            .attr("required", "")
                            .attr("aria-label", &Words::t(m, "forum.channel.say"))
                            .attr("placeholder", &m.tv("forum.channel.placeholder", &[("name", cat.name.clone().into())]))
                            .class("min-h-9 resize-none"),
                    )
                    .child(ui::button(Variant::Primary, Size::Sm).text(&Words::t(m, "forum.send"))),
            );
        }
        // Newer messages without a reload, where scripts run.
        out.push(
            el("script")
                .attr("src", &format!("{}/live.js", Site::Forum))
                .attr("defer", ""),
        );
        el("div").attr("data-forum", "channel").child(out).into()
    }
}
