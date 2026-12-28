//! The Overview pane: the web UI's home screen.

use super::super::model::{clip, PaneModel, Row, Section, Span, Tone};
use super::super::resources::{Read, Resource};
use super::{meter, phase_key, Ctx};
use crate::graph::Ask;
use crate::i18n::{format_bytes, t};
use crate::theme::C;
use crate::tr;
use serde_json::Value;

impl Ctx<'_> {
    fn app_grid(names: &[String], cols: usize) -> Vec<Vec<Span>> {
        let cell: usize = 16;
        let per_line = ((cols.saturating_sub(2)) / cell).max(1);
        names
            .chunks(per_line)
            .map(|chunk| {
                let mut spans = vec![Span::raw("  ")];
                for name in chunk {
                    spans.push(Span::new("▪ ", C::Accent));
                    let cut = clip(name, cell - 2);
                    spans.push(Span::new(
                        format!(
                            "{cut}{}",
                            " ".repeat(cell - 2 - super::super::model::width(cut))
                        ),
                        C::Ink,
                    ));
                }
                spans
            })
            .collect()
    }

    fn health_ok(&self) -> Option<bool> {
        match self.res.get(Read::Health) {
            Resource::Loading => None,
            Resource::Ok(v) => Some(v["ok"] == Value::Bool(true)),
            Resource::Error { .. } => Some(false),
        }
    }

    pub(super) fn overview(&self, cols: usize) -> PaneModel {
        let saved = self.form.saved().as_ref();
        let health = self.health_ok();
        let (health_word, tone) = match health {
            Some(true) => (t("home.header.answering"), Tone::Ok),
            None => (t("home.header.checking"), Tone::Muted),
            Some(false) => (t("home.header.notAnswering"), Tone::Crit),
        };
        let mut sections = vec![Section::new("box").row(
            Row::new(
                "name",
                saved.map_or_else(|| t("home.header.thisBox"), |s| s.host_name().clone()),
            )
            .detail(self.host.url().clone())
            .value(format!("● {health_word}"))
            .tone(tone),
        )];

        if let Some(status) = self.res.get(Read::Box(Ask::BoxStatus)).data() {
            let message = status["message"].as_str().unwrap_or_default().to_string();
            match status["state"].as_str() {
                Some("building") => sections.push(Section::new("applying").notice(
                    Tone::Accent,
                    Some(t("home.applying.title")),
                    message,
                )),
                Some("failed") => sections.push(Section::new("failed").notice(
                    Tone::Crit,
                    Some(t("home.attention.changeFailed")),
                    message,
                )),
                _ => {}
            }
        }

        sections.push(self.apps_section(cols));
        sections.push(self.storage_section(cols));
        PaneModel::new(t("shell.nav.overview"), "").with(sections)
    }

    /// The apps, as the home screen's grid has them, and the ones installed.
    fn apps_section(&self, cols: usize) -> Section {
        // The tiles of admin-ui/app/src/lib/apps.ts, in its order. Mail is left
        // out: it is drawn only once a probe of the Files app found it, and that
        // probe is not a route the envelope can reach.
        let mut names: Vec<String> = ["files", "photos"]
            .iter()
            .map(|id| t(&format!("apps.{id}.name")))
            .collect();
        names.push(t("apps.code.name"));
        names.push(t("apps.settings.name"));
        let mut installed = Vec::new();
        if let Some(apps) = self.res.get(Read::Box(Ask::AppsList)).data() {
            if apps["available"] == Value::Bool(true) {
                for app in apps["apps"].as_array().into_iter().flatten() {
                    let phase = app["phase"].as_str().unwrap_or("running");
                    let release = app["release"].as_str().unwrap_or("-");
                    installed.push(
                        Row::new(format!("installed-{release}"), release)
                            .detail(tr!(
                                "install.madeHere",
                                title = app["title"].as_str().unwrap_or(release),
                                user = app["runAs"].as_str().unwrap_or("-")
                            ))
                            .value(t(phase_key(phase)))
                            .tone(match phase {
                                "running" => Tone::Ok,
                                "failed" => Tone::Crit,
                                _ => Tone::Muted,
                            }),
                    );
                }
            }
        }
        Section::new("apps")
            .title(t("shell.nav.apps"))
            .lines(Ctx::app_grid(&names, cols.saturating_sub(2)))
            .rows(installed)
    }

    /// The storage strip: what is used here, what is lent, what is left.
    fn storage_section(&self, cols: usize) -> Section {
        let saved = self.form.saved().as_ref();
        let sharing = match self.res.get(Read::Box(Ask::BoxState)).data() {
            Some(state) => state["sharing"] == Value::Bool(true),
            None => saved.is_some_and(|s| s.sharing_my_storage().on()),
        };
        let lending = if !sharing {
            "off"
        } else if saved.is_some_and(|s| s.cluster_enable().on()) {
            "lent"
        } else {
            "waiting"
        };
        let disk = self.res.get(Read::Box(Ask::Storage)).data();
        let measured = disk
            .and_then(|d| Some((d["usedBytes"].as_f64()?, d["totalBytes"].as_f64()?)))
            .filter(|(_, total)| *total > 0.0);
        let mut legend = vec![
            Span::raw("  "),
            Span::new("█ ", C::Accent),
            Span::new(t("home.storage.onThisBox"), C::Muted),
        ];
        if let Some((used, _)) = measured {
            legend.push(Span::new(
                format!(" {}", format_bytes(Some(used))),
                C::Faint,
            ));
        }
        if lending == "lent" {
            legend.push(Span::new("   ▒ ", C::Accent));
            legend.push(Span::new(t("home.storage.lent"), C::Muted));
        }
        if let Some((used, total)) = measured {
            legend.push(Span::new("   ░ ", C::Line));
            legend.push(Span::new(t("home.storage.roomLeft"), C::Muted));
            legend.push(Span::new(
                format!(" {}", format_bytes(Some((total - used).max(0.0)))),
                C::Faint,
            ));
        }
        let bar_cols = cols.saturating_sub(6);
        let mut bar = vec![Span::raw("  ")];
        match measured {
            Some((used, total)) => bar.extend(meter(bar_cols, used, 0.0, total)),
            None => bar.push(Span::new("░".repeat(bar_cols), C::Line)),
        }
        Section::new("storage")
            .title(t("shell.nav.storage"))
            .lines(vec![bar, legend])
            .caption(t(match lending {
                "lent" => "home.storage.sharing",
                "waiting" => "home.storage.waiting",
                _ => "home.storage.local",
            }))
    }
}
