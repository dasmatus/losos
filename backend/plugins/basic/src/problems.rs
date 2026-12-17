//! The Problems pane (screens/settings/pane-problems.tsx) without a script:
//! the list from `GET /api/problems`, a report opened by `?read=<id>` as
//! the script page's dialog, and the three forms (send, stop, dismiss)
//! posted to this page. While a report waits for GitHub the page looks
//! again every three seconds, so the code and then the link appear on
//! their own.

use crate::host::Host;
use crate::view::Ctx;
use crate::web;
use losos_page::html::{el, Html};
use losos_page::i18n::{Messages, Var};
use losos_page::icons;
use losos_page::ui::{self, Size, Tone, Variant};
use losos_plugin::Request;
use serde_json::Value;

mod dialog;
mod row;

use row::ProblemRow;

/// A problem's id: the fingerprint the problems plugin keys it by.
#[must_use]
pub fn id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The report open on the page, as the box answered for it.
pub struct Reading {
    pub id: String,
    pub report: Option<Value>,
    pub sending: Value,
}

impl Reading {
    pub fn read(host: &mut dyn Host, id: &str) -> Reading {
        Reading {
            id: id.to_string(),
            report: host.get(&format!("/api/problems/{id}")),
            sending: host
                .get(&format!("/api/problems/{id}/send"))
                .unwrap_or_else(|| serde_json::json!({ "state": "idle" })),
        }
    }

    /// Whether the box is still waiting on GitHub, so the page looks again.
    #[must_use]
    pub fn waiting(&self) -> bool {
        matches!(self.sending["state"].as_str(), Some("starting" | "sign-in"))
    }
}

/// A form posted to the pane. Answers where to go next.
pub fn post(host: &mut dyn Host, req: &Request, here: &str) -> String {
    let form = web::form(&req.body);
    let field = |name: &str| web::field(&form, name).filter(|id| id_ok(id));
    if let Some(id) = field("dismiss") {
        host.call("POST", &format!("/api/problems/{id}/dismiss"), None, &[]);
        return here.to_string();
    }
    if let Some(id) = field("cancel") {
        host.call("POST", &format!("/api/problems/{id}/cancel"), None, &[]);
        return format!("{here}?read={id}");
    }
    if let Some(id) = field("send") {
        let note = web::field(&form, "note").unwrap_or_default();
        let body = serde_json::json!({ "note": note }).to_string();
        host.call(
            "POST",
            &format!("/api/problems/{id}/send"),
            Some("application/json"),
            body.as_bytes(),
        );
        return format!("{here}?read={id}");
    }
    here.to_string()
}

fn when(secs: u64) -> String {
    losos_report::problem::utc(secs)
}

/// problemSentence: what happened, in the reader's language.
#[must_use]
pub fn sentence(m: &Messages, p: &Value) -> String {
    let subject = p["unit"]
        .as_str()
        .or_else(|| p["process"].as_str())
        .unwrap_or("?");
    match p["kind"].as_str() {
        Some("crashed") => m.tv(
            "problems.kind.crashed",
            &[
                ("subject", Var::from(subject)),
                (
                    "signal",
                    Var::from(format!("SIG{}", p["signal"].as_str().unwrap_or("?"))),
                ),
            ],
        ),
        Some("out-of-memory") => m.tv(
            "problems.kind.outOfMemory",
            &[("subject", Var::from(subject))],
        ),
        _ => m.tv(
            "problems.kind.failed",
            &[
                ("subject", Var::from(subject)),
                (
                    "result",
                    Var::from(p["result"].as_str().unwrap_or("failed")),
                ),
            ],
        ),
    }
}

fn sending_state(m: &Messages, sending: &Value) -> Html {
    match sending["state"].as_str() {
        Some("starting") => el("p")
            .class("flex items-center gap-2 text-sm text-muted")
            .attr("role", "status")
            .child(ui::spinner(14, "", ""))
            .text(&m.t("problems.send.starting"))
            .into(),
        Some("sign-in") => {
            let uri = sending["uri"].as_str().unwrap_or_default();
            el("div")
                .class("flex flex-col items-start gap-2 rounded-control border border-line bg-surface p-3")
                .attr("role", "status")
                .attr("data-testid", "problem-sign-in")
                .child(
                    el("p")
                        .class("text-sm text-ink")
                        .text(&m.t("problems.send.enterCode")),
                )
                .child(
                    el("p")
                        .class("font-mono text-2xl font-medium tracking-[0.2em] text-ink select-all")
                        .attr("data-testid", "problem-code")
                        .text(sending["code"].as_str().unwrap_or_default()),
                )
                .child(
                    ui::link_button(uri, Variant::Secondary, Size::Sm)
                        .attr("target", "_blank")
                        .attr("rel", "noopener noreferrer")
                        .text(&m.tv(
                            "problems.send.open",
                            &[(
                                "address",
                                Var::from(
                                    uri.trim_start_matches("https://")
                                        .trim_start_matches("http://"),
                                ),
                            )],
                        )),
                )
                .child(
                    el("p")
                        .class("flex items-center gap-2 text-[12.5px] text-muted")
                        .child(ui::spinner(12, "", ""))
                        .text(&m.t("problems.send.waiting")),
                )
                .into()
        }
        Some("sent") => {
            let url = sending["url"].as_str().unwrap_or_default();
            el("p")
                .class("text-sm text-ok")
                .attr("role", "status")
                .attr("data-testid", "problem-sent")
                .text(&m.t(if sending["existing"] == true {
                    "problems.send.addedTo"
                } else {
                    "problems.send.opened"
                }))
                .text(" ")
                .child(
                    el("a")
                        .attr("href", url)
                        .attr("target", "_blank")
                        .attr("rel", "noopener noreferrer")
                        .class("font-medium underline")
                        .text(url.trim_start_matches("https://")),
                )
                .into()
        }
        Some("cancelled") => el("p")
            .class("text-sm text-muted")
            .text(&m.t("problems.send.cancelled"))
            .into(),
        Some("failed") => el("p")
            .class("text-sm text-crit")
            .attr("role", "alert")
            .text(sending["message"].as_str().unwrap_or_default())
            .into(),
        _ => Html::new(),
    }
}

/// The pane: `list` is `GET /api/problems`, `reading` the report open.
#[must_use]
pub fn pane(ctx: &Ctx, list: Option<&Value>, reading: Option<&Reading>) -> Html {
    let m = &ctx.m;
    let header = ui::pane_header(
        &m.t("settings.panes.problems.label"),
        &m.t("settings.panes.problems.summary"),
    );
    let Some(list) = list else {
        return el("div")
            .child(header)
            .child(
                ui::pane_section().child(ui::group().child(ui::row().child(ui::row_text(
                    &m.t("problems.unavailable"),
                    None,
                    None,
                )))),
            )
            .into();
    };
    let repository = list["reporting"]["repository"].as_str();
    let can_send = repository.is_some();
    let problems: &[Value] = list["problems"].as_array().map_or(&[], Vec::as_slice);
    let open: Vec<&Value> = problems.iter().filter(|p| p["dismissed"] != true).collect();
    let gone: Vec<&Value> = problems.iter().filter(|p| p["dismissed"] == true).collect();

    let reporting = ui::pane_section()
        .child(ui::group_title(&m.t("problems.reports.title")))
        .child(
            ui::group().child(
                ui::row()
                    .child(ui::row_text_hint(
                        &match repository {
                            Some(r) => m.tv("problems.reports.on", &[("repository", Var::from(r))]),
                            None => m.t("problems.reports.off"),
                        },
                        &m.t(if can_send {
                            "problems.reports.onDetail"
                        } else {
                            "problems.reports.offDetail"
                        }),
                        None,
                    ))
                    .child(ui::badge(
                        Tone::Outline,
                        &m.t(if can_send {
                            "problems.badge.askFirst"
                        } else {
                            "problems.badge.localOnly"
                        }),
                    )),
            ),
        )
        .child(ui::group_caption(
            Html::text(&m.t("problems.reports.caption")).with(" ").with(
                el("a")
                    .attr("href", "/handbook/manual/problem-reports/")
                    .attr("target", "_blank")
                    .attr("rel", "noopener noreferrer")
                    .class("text-accent hover:underline")
                    .text(&m.t("problems.reports.more")),
            ),
        ));

    let mut group = ui::group();
    if open.is_empty() {
        group = group.child(ui::row().child(ui::row_text_hint(
            &m.t("problems.none"),
            &m.t("problems.noneDetail"),
            None,
        )));
    }
    for p in &open {
        group = group.child(ProblemRow { ctx, problem: p }.html(can_send));
    }
    let listed = ui::pane_section()
        .child(ui::group_title(&m.t("problems.list.title")))
        .child(group);

    let dismissed: Option<Html> = (!gone.is_empty()).then(|| {
        let mut g = ui::group();
        for p in &gone {
            g = g.child(ProblemRow { ctx, problem: p }.html(can_send));
        }
        ui::pane_section()
            .child(ui::group_title(&m.t("problems.dismissed.title")))
            .child(g)
            .child(ui::group_caption(Html::text(
                &m.t("problems.dismissed.caption"),
            )))
            .into()
    });

    el("div")
        .attr("data-basic-problems", "")
        .child(header)
        .child(
            el("div")
                .class("animate-fade-in")
                .child(reporting)
                .child(listed)
                .child(dismissed),
        )
        .child(reading.map(|r| r.dialog(ctx, repository)))
        .into()
}

#[must_use]
pub fn glyph() -> &'static str {
    icons::ALERT_02
}
