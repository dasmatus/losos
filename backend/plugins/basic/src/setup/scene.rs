//! The setup page around a step: the rail, the notice of a box without a
//! TPM, the language, the salmon and the cells that clear off a new step
//! (screens/Wizard.tsx, StepRail.tsx, Salmon.tsx, cells.ts). What moves
//! there on a canvas moves here in basic-setup.css.

use super::cells::Cells;
use super::finish::Finish;
use super::parts::Parts;
use super::progress::{Progress, Signed, Step};
use super::steps::Steps;
use crate::host::Host;
use crate::view;
use alloc::{format, string::String, vec::Vec};
use losos_page::html::{el, El, Html};
use losos_page::i18n::Messages;
use losos_page::icons;
use losos_page::language_picker::LanguagePicker;
use losos_page::shell::{Assets, Frame, Prefs};
use losos_page::ui::{self, Toast};
use serde_json::Value;

#[derive(losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Scene<'a> {
    messages: &'a Messages,
    step: Step,
    steps: Steps,
    no_tpm: bool,
}

impl Scene<'_> {
    /// The box unlocks its disk from a key file (no-tpm-notice.tsx).
    pub(crate) fn runs_without_tpm(options: Option<&Value>) -> bool {
        options
            .and_then(|document| document["options"].as_array())
            .and_then(|rows| rows.iter().find(|row| row["name"] == "tpm.enable"))
            .is_some_and(|row| row["current"] == false)
    }

    /// The setup's own stylesheet, which only its pages load: it has rules
    /// for a whole printed page.
    pub(crate) fn sheet(host: &mut dyn Host) -> Vec<String> {
        host.ui_file("basic/setup.html").map_or_default(|sheet| {
            Assets::from_index(&String::from_utf8_lossy(&sheet)).into_styles()
        })
    }

    pub(crate) fn page(
        &self,
        host: &mut dyn Host,
        prefs: &Prefs,
        refresh: Option<u32>,
        body: Html,
        moved: bool,
        toasts: &[Toast],
    ) -> Html {
        let messages = self.messages;
        let mut assets = view::assets(host);
        assets.styles_mut().extend(Self::sheet(host));
        let here = self.step.href();
        let title = messages.t("home.setup.title");
        let frame = Frame::build()
            .m(messages)
            .assets(&assets)
            .prefs(prefs)
            .here(&here)
            .title(&title)
            .person(None)
            .nav(&[])
            .tabs(&[])
            .rail_moved(false)
            .refresh(refresh)
            .pins(None)
            .page(None)
            .box_name(None)
            .done();
        let language = LanguagePicker::new(&frame, "wizard-language");
        let foot = el("div")
            .class("wizard-foot")
            .child(language.draw())
            .child(Self::salmon());
        let body = Html::from(self.wizard(body).child(foot))
            .with(moved.then(Cells::wipe).unwrap_or_default())
            .with(ui::toasts(
                &messages.t("ui.dismiss"),
                &messages.t("ui.confirmations"),
                toasts,
            ));
        frame.document(&body)
    }

    /// The last step's card, over the desktop, and the cells that clear off
    /// both when they have just `arrived`.
    pub(crate) fn dock(
        messages: &Messages,
        progress: &Progress,
        how: Signed,
        no_tpm: bool,
        host: &str,
        arrived: bool,
    ) -> Html {
        let steps = Steps::new(how == Signed::PlainHttp, how != Signed::Person);
        let scene = Scene {
            messages,
            step: Step::Finish,
            steps,
            no_tpm,
        };
        let finish = Finish::new(messages, progress);
        let card = scene
            .wizard(finish.home(how, Step::Passkey, host))
            .class("wizard-dock")
            .attr("data-docked", "true");
        Html::from(card).with(arrived.then(Cells::wipe).unwrap_or_default())
    }

    fn wizard(&self, body: Html) -> El {
        let messages = self.messages;
        let title = format!("wizard.steps.{}", self.step.code());
        let section = el("section")
            .attr("tabindex", "-1")
            .attr("aria-label", &messages.t(&title))
            .class("outline-none")
            .child(body);
        el("div")
            .attr("data-testid", "wizard")
            .attr("data-step", self.step.code())
            .class("wizard-page")
            .child(
                el("div")
                    .class("wizard-step")
                    .child(self.rail())
                    .child(self.no_tpm.then(|| self.no_tpm_notice()))
                    .child(section),
            )
    }

    fn rail(&self) -> El {
        let messages = self.messages;
        let steps = self.steps.active();
        let here = self.steps.place(self.step);
        let count = [
            ("current", (here + 1).into()),
            ("total", steps.len().into()),
        ];
        let position = messages.tv("wizard.rail.position", &count);
        let cells = steps.iter().enumerate().map(|(place, step)| {
            let title = messages.t(&format!("wizard.steps.{}", step.code()));
            let vars = [("step", title.as_str().into())];
            let label = match place.cmp(&here) {
                core::cmp::Ordering::Less => messages.tv("wizard.rail.done", &vars),
                core::cmp::Ordering::Equal => messages.tv("wizard.rail.current", &vars),
                core::cmp::Ordering::Greater => title,
            };
            el("li")
                .attr_opt("aria-current", (place == here).then_some("step"))
                .attr_opt("data-reached", (place <= here).then_some("true"))
                .child(el("span").class("sr-only").text(&label))
        });
        el("div")
            .class("wizard-rail")
            .child(
                el("ol")
                    .attr("aria-label", &messages.t("wizard.rail.label"))
                    .class("flex gap-1")
                    .children(cells),
            )
            .child(el("p").class("sr-only").text(&position))
    }

    fn no_tpm_notice(&self) -> Html {
        let messages = self.messages;
        let body = Html::from(el("p").text(&messages.t("ui.noTpm.body")))
            .with(Parts::help("reference/tpm", &messages.t("ui.noTpm.link")));
        let title = messages.t("ui.noTpm.title");
        ui::alert("warn", Some(icons::SECURITY_LOCK), Some(&title), body)
            .class("mb-5")
            .attr("data-notice", "no-tpm")
            .into()
    }

    /// The photo in upright strips: eight groups of eight.
    fn salmon() -> El {
        el("span")
            .attr("aria-hidden", "true")
            .class("wizard-salmon wizard-coho")
            .children((0..8).map(|_| el("b").children((0..8).map(|_| el("i")))))
    }
}
