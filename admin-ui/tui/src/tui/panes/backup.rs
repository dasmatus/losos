//! The Backup pane.

use super::super::model::{Control, Job, PaneModel, Row, Section, Tone};
use super::super::resources::{Read, Resource};
use super::{settings_base, Ctx, PaneId};
use crate::graph::Ask;
use crate::i18n::{format_bytes, format_unix, t};
use crate::tr;
use serde_json::Value;

impl Ctx<'_> {
    pub(super) fn backup(&self) -> PaneModel {
        let base = settings_base(PaneId::Backup);
        let view = match self.res.get(Read::Box(Ask::BackupStatus)) {
            Resource::Loading => {
                return base.with(vec![Section::new("l")
                    .row(Row::new("l", t("panes.backup.loading")).tone(Tone::Muted))])
            }
            Resource::Error { message, .. } => {
                return base.with(vec![Section::new("e").row(
                    Row::new("e", t("panes.backup.unreachable"))
                        .detail(message.clone())
                        .tone(Tone::Crit),
                )])
            }
            Resource::Ok(v) => v,
        };
        let target = &view["target"];
        let has_target = target.is_object();
        let mut sections = Vec::new();
        sections.push(Ctx::target_section(target, has_target));
        let job = Some(&view["job"]).filter(|j| j["kind"] == "backup");
        let job_state = job.and_then(|j| j["state"].as_str());
        let last = &view["last"];
        let mut last_row =
            Row::new("last", t("panes.backup.runs.last")).detail(if last.is_object() {
                tr!(
                    "panes.backup.runs.lastDetail",
                    size = format_bytes(last["bytes"].as_f64()),
                    count = last["files"].as_f64().unwrap_or(0.0)
                )
            } else {
                t("panes.backup.runs.never")
            });
        if let Some(time) = last["time"].as_f64() {
            last_row = last_row.value(format_unix(time));
        }
        let mut runs = vec![last_row];
        if job_state == Some("running") {
            runs.push(
                Row::new("running", t("panes.backup.runs.running"))
                    .detail(t("panes.backup.runs.runningDetail"))
                    .tone(Tone::Accent),
            );
        }
        if job_state == Some("failed") {
            runs.push(
                Row::new("failed", t("panes.backup.runs.failed"))
                    .detail(
                        job.and_then(|j| j["message"].as_str())
                            .unwrap_or_default()
                            .to_string(),
                    )
                    .tone(Tone::Crit),
            );
        }
        let mut now = Row::new("now", t("panes.backup.runs.now")).control(Control::Run {
            label: t("panes.backup.runs.button"),
            disabled: !has_target || job_state == Some("running"),
            confirm: None,
            job: Some(Job::RunBackup),
        });
        if !has_target {
            now = now.detail(t("panes.backup.runs.needsTarget"));
        }
        runs.push(now);
        sections.push(
            Section::new("runs")
                .title(t("panes.backup.runs.title"))
                .rows(runs)
                .caption(t("panes.backup.runs.caption")),
        );
        sections.push(Section::new("web").caption(t("tui.backup.inWeb")));
        base.with(sections)
    }

    /// Where the backups go: the bucket, its class and the key that opens it.
    fn target_section(target: &Value, has_target: bool) -> Section {
        let target_rows = if has_target {
            let bucket = target["bucket"].as_str().unwrap_or("-");
            let prefix = target["prefix"].as_str().unwrap_or_default();
            let class = target["storageClass"].as_str().unwrap_or("standard");
            vec![
                Row::new("endpoint", t("panes.backup.target.endpoint"))
                    .value(target["endpoint"].as_str().unwrap_or("-"))
                    .tone(Tone::Ink),
                Row::new("bucket", t("panes.backup.target.bucket"))
                    .value(if prefix.is_empty() {
                        bucket.to_string()
                    } else {
                        format!("{bucket}/{prefix}")
                    })
                    .tone(Tone::Ink),
                Row::new("class", t("panes.backup.target.class"))
                    .value(if class == "standard" {
                        t("panes.backup.target.classStandard")
                    } else {
                        class.to_string()
                    })
                    .tone(Tone::Ink),
                Row::new("key", t("panes.backup.target.key"))
                    .value(target["accessKeyId"].as_str().unwrap_or("-"))
                    .tone(Tone::Ink),
            ]
        } else {
            vec![Row::new("none", t("tui.backup.noTarget")).tone(Tone::Muted)]
        };
        Section::new("target")
            .title(t("panes.backup.target.title"))
            .rows(target_rows)
            .caption(t("panes.backup.target.caption"))
    }
}
