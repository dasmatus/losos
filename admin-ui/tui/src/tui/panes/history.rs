//! The History pane: the configuration's commits and where they went.

use super::super::model::{Control, Job, PaneModel, Row, Section, Tone};
use super::{join_nonempty, loading_section, settings_base, short, Ctx, PaneId};
use crate::i18n::{format_iso, t};
use crate::tr;
use serde_json::Value;

impl Ctx<'_> {
    pub(super) fn history(&self) -> PaneModel {
        let base = settings_base(PaneId::History);
        let config = self.res.get("/api/config");
        if let Some(waiting) = loading_section("config", config) {
            return base.with(vec![waiting]);
        }
        let c = config.data().cloned().unwrap_or_default();
        let repo = &c["repository"];
        let url = &self.host.url;
        let mut sections = Vec::new();
        sections.push(Ctx::repo_section(&c, url));

        if repo.is_object() {
            let sync = &c["sync"];
            sections.push(
                Section::new("sync").title(t("history.sync.title")).row(
                    Row::new("sync", Ctx::state_line("history.sync.state", sync))
                        .detail(join_nonempty(
                            &[
                                sync["detail"].as_str().unwrap_or_default().to_string(),
                                sync["remoteHead"]
                                    .as_str()
                                    .map(|h| tr!("history.sync.remote", sha = short(h)))
                                    .unwrap_or_default(),
                            ],
                            "\n",
                        ))
                        .control(Control::Run {
                            label: t("history.sync.now"),
                            disabled: false,
                            confirm: None,
                            job: Some(Job::SyncConfig),
                        }),
                ),
            );
        }

        sections.push(Ctx::update_section(&c));
        let log = c["log"].as_array().cloned().unwrap_or_default();
        let commits = if log.is_empty() {
            vec![Row::new("empty", t("history.commits.empty")).tone(Tone::Muted)]
        } else {
            log.iter()
                .map(|entry| {
                    let sha = entry["sha"].as_str().unwrap_or_default();
                    Row::new(
                        format!("commit-{sha}"),
                        entry["subject"].as_str().unwrap_or_default(),
                    )
                    .detail(entry["when"].as_str().map(format_iso).unwrap_or_default())
                    .value(short(sha))
                })
                .collect()
        };
        sections.push(
            Section::new("commits")
                .title(t("history.commits.title"))
                .rows(commits)
                .caption(t("history.commits.caption")),
        );
        base.with(sections)
    }

    /// The configuration's repository in `LosOS` Repos, and how to clone it.
    fn repo_section(config: &Value, url: &str) -> Section {
        let repo = &config["repository"];
        let head = &config["head"];
        let mut repo_rows = Vec::new();
        if repo.is_object() {
            repo_rows.push(
                Row::new("git", t("history.repo.onGit"))
                    .detail(format!(
                        "{}/{}",
                        repo["owner"].as_str().unwrap_or("-"),
                        repo["name"].as_str().unwrap_or("-")
                    ))
                    .value(format!("{url}{}", repo["url"].as_str().unwrap_or_default())),
            );
        }
        if head.is_object() {
            repo_rows.push(
                Row::new("branch", t("history.repo.branch"))
                    .value(head["branch"].as_str().unwrap_or("-"))
                    .tone(Tone::Ink),
            );
        }
        repo_rows.push(
            Row::new("head", t("history.repo.head"))
                .value(head["sha"].as_str().map_or("-".to_string(), short))
                .tone(Tone::Ink),
        );
        if repo.is_object() {
            repo_rows.push(Row::new("clone", t("history.repo.clone")).detail(format!(
                "{url}{}.git",
                repo["url"].as_str().unwrap_or_default()
            )));
        }
        Section::new("repo")
            .title(t("history.repo.title"))
            .rows(repo_rows)
            .caption(t(if repo.is_object() {
                "history.repo.caption"
            } else {
                "history.repo.off"
            }))
    }

    /// Where updates come from, and the last time the box took one.
    fn update_section(config: &Value) -> Section {
        let upstream = &config["upstream"];
        let report = &upstream["report"];
        let mut upstream_rows = Vec::new();
        if let Some(source) = upstream["url"].as_str() {
            upstream_rows.push(
                Row::new("source", t("history.update.source"))
                    .detail(source)
                    .value(upstream["branch"].as_str().unwrap_or("-"))
                    .tone(Tone::Ink),
            );
        }
        let mut report_row = Row::new("report", Ctx::state_line("history.update.state", report))
            .detail(join_nonempty(
                &[
                    report["detail"].as_str().unwrap_or_default().to_string(),
                    report["remoteHead"]
                        .as_str()
                        .map(|h| tr!("history.update.remote", sha = short(h)))
                        .unwrap_or_default(),
                ],
                "\n",
            ));
        // Update now, only on a box that follows a channel: the same follow the
        // nightly update makes, then the rebuild that installs what it took.
        if upstream["url"].is_string() {
            report_row = report_row.control(Control::Run {
                label: t("history.update.now"),
                disabled: false,
                confirm: None,
                job: Some(Job::UpdateConfig),
            });
        }
        upstream_rows.push(report_row);
        Section::new("update")
            .title(t("history.update.title"))
            .rows(upstream_rows)
            .caption(t(if upstream["url"].is_string() {
                "history.update.caption"
            } else {
                "history.update.off"
            }))
    }

    /// A sync report's state, and when it last synced.
    fn state_line(prefix: &str, report: &Value) -> String {
        join_nonempty(
            &[
                t(&format!(
                    "{prefix}.{}",
                    report["state"].as_str().unwrap_or("idle")
                )),
                report["syncedAt"]
                    .as_str()
                    .map(|at| tr!("history.sync.lastAt", when = format_iso(at)))
                    .unwrap_or_default(),
            ],
            "  ·  ",
        )
    }
}
