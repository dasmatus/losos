//! The Mesh pane: the edge gateway, joining the mesh and lending compute.

use super::super::form::{SettingKey, Settings};
use super::super::model::{Control, EditTarget, PaneModel, Row, Section, Span, Tone};
use super::super::resources::Read;
use super::{edge_status_section, form_loading, settings_base, Ctx, Hours, PaneId};
use crate::graph::Ask;
use crate::i18n::t;
use crate::theme::C;
use crate::tr;
use serde_json::Value;

impl Ctx<'_> {
    pub(super) fn mesh(&self) -> PaneModel {
        let base = settings_base(PaneId::Mesh);
        let edge = self.res.get(Read::Box(Ask::EdgeStatus));
        let mut sections = Vec::new();
        let reachable = edge.data().map(|e| e["reachable"] == Value::Bool(true));

        let edgeless = edge
            .data()
            .is_some_and(|e| e["edgeless"] == Value::Bool(true));
        sections.push(
            edge_status_section(edge, self.now).caption(t(if edgeless {
                "panes.mesh.edge.edgelessCaption"
            } else if edge
                .data()
                .is_some_and(|e| e["official"] == Value::Bool(true))
            {
                "panes.mesh.edge.caption"
            } else if reachable == Some(true) {
                "panes.mesh.edge.captionCompany"
            } else {
                "panes.mesh.edge.caption"
            })),
        );

        if let Some(waiting) = form_loading(self.form) {
            sections.extend(waiting);
            return base.with(sections);
        }
        let draft = self.form.draft().as_ref().expect("form is ready");
        let blocked = reachable == Some(false);
        let join_refused = blocked
            && !self
                .form
                .saved()
                .as_ref()
                .is_some_and(|s| s.cluster_enable().on());
        let joined = draft.cluster_enable().on();

        let mut join = Row::new("join", t("panes.mesh.join")).control(Control::Toggle {
            on: joined,
            disabled: join_refused,
            key: SettingKey::ClusterEnable,
        });
        if join_refused {
            join = join.detail(t(if edgeless {
                "panes.mesh.edge.edgelessNeeded"
            } else {
                "panes.mesh.edge.needed"
            }));
        }
        sections.push(
            Section::new("join")
                .title(t("panes.mesh.otherBoxes"))
                .row(join)
                .caption(t("panes.mesh.joinCaption")),
        );

        sections.push(self.mesh_spare_section(draft, joined));
        base.with(sections)
    }

    /// Lending compute in the spare hours, and the hours themselves.
    fn mesh_spare_section(&self, draft: &Settings, joined: bool) -> Section {
        let window_off = !joined;
        let mut lend = Row::new("lend", t("panes.mesh.lend"))
            .control(Control::Toggle {
                on: draft.share_compute().on(),
                disabled: window_off,
                key: SettingKey::ShareCompute,
            })
            .extra({
                let mut extra = Hours::hour_strip(
                    draft.compute_window_start(),
                    draft.compute_window_end(),
                    !draft.share_compute().on() || window_off,
                );
                extra.push(vec![Span::new(
                    Hours::describe_window(
                        draft.compute_window_start(),
                        draft.compute_window_end(),
                    ),
                    C::Muted,
                )]);
                extra
            });
        if window_off {
            lend = lend.detail(t("panes.mesh.joinFirst"));
        }
        let problem = self.form.problems().into_compute_window();
        let mut until = Row::new("until", t("panes.mesh.lendUntil")).control(Control::Edit {
            value: draft.compute_window_end().clone(),
            prompt: t("panes.mesh.lendUntil"),
            masked: false,
            disabled: window_off,
            target: EditTarget::Setting(SettingKey::ComputeWindowEnd),
        });
        if let Some(p) = problem {
            until = until.detail(p).tone(Tone::Crit);
        }
        Section::new("spare")
            .title(t("panes.mesh.spareTime"))
            .rows(vec![
                lend,
                Row::new("from", t("panes.mesh.lendFrom")).control(Control::Edit {
                    value: draft.compute_window_start().clone(),
                    prompt: t("panes.mesh.lendFrom"),
                    masked: false,
                    disabled: window_off,
                    target: EditTarget::Setting(SettingKey::ComputeWindowStart),
                }),
                until,
            ])
            .caption(tr!("panes.mesh.windowCaption", your = t("panes.mesh.your")))
    }
}
