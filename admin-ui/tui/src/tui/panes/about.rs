//! The About pane, and the terminal client's own section in it.

use super::super::form::Settings;
use super::super::model::{PaneModel, Row, Section, Tone};
use super::{form_loading, settings_base, Ctx, Hours, PaneId, VERSION};
use crate::i18n::t;
use crate::tr;
use crate::vault::{group_fingerprint, HostRecord};

impl Ctx<'_> {
    pub(super) fn about(&self) -> PaneModel {
        let base = settings_base(PaneId::About);
        if let Some(waiting) = form_loading(self.form) {
            return base.with(waiting);
        }
        let saved = self.form.saved().as_ref().expect("form is ready");
        let url = self.host.url();
        // The scheme this client reached the box over, as the web page takes
        // its own.
        let by_name = format!(
            "{}://{}.local",
            if url.starts_with("https://") {
                "https"
            } else {
                "http"
            },
            saved.host_name()
        );
        let storage_key = if !saved.sharing_my_storage().on() {
            "panes.about.storageLocal"
        } else if saved.cluster_enable().on() {
            "panes.about.storageShared"
        } else {
            "panes.about.storageWaiting"
        };
        let yes_no = |b: bool| {
            t(if b {
                "panes.about.yes"
            } else {
                "panes.about.no"
            })
        };
        let mut box_rows = vec![
            Row::new("called", t("panes.about.called"))
                .value(saved.host_name().clone())
                .tone(Tone::Ink),
            Row::new("reached", t("panes.about.reachedAt"))
                .value(url.clone())
                .tone(Tone::Ink),
        ];
        if by_name != *url {
            box_rows.push(
                Row::new("byname", t("panes.about.byName"))
                    .value(by_name)
                    .tone(Tone::Ink),
            );
        }
        box_rows.push(
            Row::new("storage", t("panes.about.storage"))
                .value(t(storage_key))
                .tone(Tone::Accent),
        );
        box_rows.push(
            Row::new("outside", t("panes.about.reachableOutside"))
                .value(yes_no(saved.proxy_enable().on())),
        );
        base.with(vec![
            Section::new("box")
                .title(t("panes.about.thisBox"))
                .rows(box_rows)
                .caption(tr!(
                    "panes.about.addressCaption",
                    name = format!("{}.local", saved.host_name())
                )),
            Section::new("handbook")
                .title(t("panes.about.handbook"))
                .row(
                    Row::new("handbook", t("panes.about.handbook"))
                        .value(format!("{url}/handbook/"))
                        .tone(Tone::Accent),
                )
                .caption(t("panes.about.handbookCaption")),
            Ctx::about_spare_section(saved),
            Section::new("current")
                .title(t("panes.about.current"))
                .rows(vec![
                    Row::new("updates", t("panes.about.updates"))
                        .value(tr!("panes.about.everyNightAt", time = "03:00")),
                    Row::new("restarts", t("panes.about.restarts"))
                        .value(tr!("panes.about.everyNightAt", time = "00:07")),
                ])
                .caption(t("panes.about.caption")),
            Ctx::terminal_section(self.host),
        ])
    }

    /// When this box lends its compute, if it does.
    fn about_spare_section(saved: &Settings) -> Section {
        let lent = saved.cluster_enable().on() && saved.share_compute().on();
        Section::new("spare")
            .title(t("panes.about.spareTime"))
            .rows(vec![
                Row::new("mesh", t("panes.about.onMesh")).value(t(
                    if saved.cluster_enable().on() {
                        "panes.about.joined"
                    } else {
                        "panes.about.notJoined"
                    },
                )),
                Row::new("lent", t("panes.about.lentOut")).value(if lent {
                    format!(
                        "{}-{}",
                        saved.compute_window_start(),
                        saved.compute_window_end()
                    )
                } else {
                    t("panes.about.never")
                }),
            ])
            .caption(if lent {
                Hours::describe_window(saved.compute_window_start(), saved.compute_window_end())
            } else {
                t("panes.about.idle")
            })
    }

    /// The client's own facts, the last section of About.
    fn terminal_section(host: &HostRecord) -> Section {
        let mut rows = vec![Row::new("client", t("tui.about.client"))
            .value(format!("losos {VERSION}"))
            .tone(Tone::Ink)];
        if !host.fingerprint().is_empty() {
            rows.push(
                Row::new("hostkey", t("tui.about.hostKey"))
                    .detail(group_fingerprint(host.fingerprint())),
            );
        }
        if !host.key_fingerprint().is_empty() {
            rows.push(
                Row::new("userkey", t("tui.about.userKey"))
                    .detail(group_fingerprint(host.key_fingerprint())),
            );
        }
        Section::new("terminal")
            .title(t("tui.about.title"))
            .rows(rows)
            .caption(t("tui.about.webOnly"))
    }
}
